//! Compares the listings of two revisions and renders the changes.

use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::listing::{Listing, Tier};

/// The changes of the interfaces between two revisions.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Diff {
    /// The changes of each tier and crate that changed, in tier order.
    pub groups: Vec<Group>,
}

/// The changes of one tier of one crate, with its entries that did not
/// change, so that a report can show the whole interface.
#[derive(Debug, Serialize, Deserialize)]
pub struct Group {
    pub tier: Tier,
    #[serde(rename = "crate")]
    pub krate: String,
    pub added: Vec<Entry>,
    pub removed: Vec<Entry>,
    pub changed: Vec<Changed>,
    pub unchanged: Vec<Entry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub path: String,
    pub declaration: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Changed {
    pub path: String,
    pub base: String,
    pub head: String,
}

impl Group {
    fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
}

/// The changes from `base` to `head`. A path that moves to another tier is
/// removed from one tier and added to the other.
pub fn diff(base: &Listing, head: &Listing) -> Diff {
    let empty = Default::default();
    let mut keys: Vec<_> = base.keys().chain(head.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut groups = Vec::new();
    for key in keys {
        let before = base.get(key).unwrap_or(&empty);
        let after = head.get(key).unwrap_or(&empty);
        let mut group = Group {
            tier: key.0,
            krate: key.1.clone(),
            added: Vec::new(),
            removed: Vec::new(),
            changed: Vec::new(),
            unchanged: Vec::new(),
        };
        for (path, declaration) in after {
            match before.get(path) {
                None => group.added.push(entry(path, declaration)),
                Some(old) if old != declaration => group.changed.push(Changed {
                    path: path.clone(),
                    base: old.clone(),
                    head: declaration.clone(),
                }),
                Some(_) => group.unchanged.push(entry(path, declaration)),
            }
        }
        for (path, declaration) in before {
            if !after.contains_key(path) {
                group.removed.push(entry(path, declaration));
            }
        }
        if !group.is_empty() {
            groups.push(group);
        }
    }
    Diff { groups }
}

fn entry(path: &str, declaration: &str) -> Entry {
    Entry {
        path: path.to_owned(),
        declaration: declaration.to_owned(),
    }
}

impl Diff {
    /// Keeps only the groups of `tiers`.
    pub fn retain_tiers(&mut self, tiers: &[Tier]) {
        self.groups.retain(|group| tiers.contains(&group.tier));
    }

    /// The changes as diff lines, with a heading for each tier and crate.
    /// With `context`, only that many unchanged lines stay around each change.
    pub fn text(&self, context: Option<usize>) -> String {
        let mut out = String::new();
        let mut tier = None;
        for group in &self.groups {
            if tier != Some(group.tier) {
                tier = Some(group.tier);
                let _ = writeln!(out, "# {}\n", group.tier.title());
            }
            let _ = writeln!(out, "## {}\n", group.krate);
            out.push_str(&group.lines(context));
            out.push('\n');
        }
        if out.is_empty() {
            out.push_str("No interface changes.\n");
        }
        out
    }

    /// The changes as Markdown, with a diff block for each tier and crate.
    /// With `context`, only that many unchanged lines stay around each change.
    pub fn markdown(&self, title: &str, context: Option<usize>) -> String {
        let mut out = format!("# {title}\n\n");
        if self.groups.is_empty() {
            out.push_str("No interface changes.\n");
            return out;
        }
        let mut tier = None;
        for group in &self.groups {
            if tier != Some(group.tier) {
                tier = Some(group.tier);
                let _ = writeln!(out, "## {}\n", group.tier.title());
            }
            let _ = writeln!(
                out,
                "### `{}` (+{} -{} ~{})\n",
                group.krate,
                group.added.len(),
                group.removed.len(),
                group.changed.len()
            );
            let _ = writeln!(out, "```diff\n{}```\n", group.lines(context));
        }
        out
    }
}

impl Group {
    /// The entries in path order, as the lines of a unified diff: `+` for an
    /// added entry, `-` for a removed one, both for a changed one, and a
    /// space for an unchanged one. With `context`, a run of more unchanged
    /// lines becomes `...`.
    fn lines(&self, context: Option<usize>) -> String {
        let mut lines: Vec<(&str, u8, String)> = Vec::new();
        for entry in &self.unchanged {
            lines.push((
                &entry.path,
                0,
                format!("  {}", line(&entry.path, &entry.declaration)),
            ));
        }
        for entry in &self.added {
            lines.push((
                &entry.path,
                2,
                format!("+ {}", line(&entry.path, &entry.declaration)),
            ));
        }
        for entry in &self.removed {
            lines.push((
                &entry.path,
                1,
                format!("- {}", line(&entry.path, &entry.declaration)),
            ));
        }
        for changed in &self.changed {
            lines.push((
                &changed.path,
                1,
                format!("- {}", line(&changed.path, &changed.base)),
            ));
            lines.push((
                &changed.path,
                2,
                format!("+ {}", line(&changed.path, &changed.head)),
            ));
        }
        lines.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        let keep: Vec<bool> = match context {
            None => vec![true; lines.len()],
            Some(context) => {
                let changes: Vec<usize> = (0..lines.len()).filter(|&i| lines[i].1 != 0).collect();
                (0..lines.len())
                    .map(|i| changes.iter().any(|&c| c.abs_diff(i) <= context))
                    .collect()
            }
        };
        let mut out = String::new();
        let mut skipped = false;
        for ((_, _, line), keep) in lines.iter().zip(keep) {
            if keep {
                out.push_str(line);
                out.push('\n');
                skipped = false;
            } else if !skipped {
                out.push_str("...\n");
                skipped = true;
            }
        }
        out
    }
}

/// The line of an entry. The path of an impl is its whole entry.
fn line(path: &str, declaration: &str) -> String {
    if declaration.is_empty() {
        path.to_owned()
    } else {
        format!("{path}  {declaration}")
    }
}

/// The listing as lines of paths and declarations, with a heading for each
/// tier and crate.
pub fn listing_text(listing: &Listing) -> String {
    let mut out = String::new();
    let mut tier = None;
    for ((group_tier, krate), entries) in listing {
        if tier != Some(*group_tier) {
            tier = Some(*group_tier);
            let _ = writeln!(out, "# {}\n", group_tier.title());
        }
        let _ = writeln!(out, "## {krate}\n");
        for (path, declaration) in entries {
            let _ = writeln!(out, "{}", line(path, declaration));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(entries: &[(Tier, &str, &str, &str)]) -> Listing {
        let mut listing = Listing::new();
        for (tier, krate, path, declaration) in entries {
            listing
                .entry((*tier, krate.to_string()))
                .or_default()
                .insert(path.to_string(), declaration.to_string());
        }
        listing
    }

    #[test]
    fn sorts_changes_by_kind() {
        let base = listing(&[
            (Tier::User, "a", "a::f", "pub fn f()"),
            (Tier::User, "a", "a::g", "pub fn g()"),
            (Tier::User, "a", "a::same", "pub fn same()"),
        ]);
        let head = listing(&[
            (Tier::User, "a", "a::f", "pub fn f(x: u32)"),
            (Tier::User, "a", "a::h", "pub fn h()"),
            (Tier::User, "a", "a::same", "pub fn same()"),
        ]);
        let diff = diff(&base, &head);
        assert_eq!(diff.groups.len(), 1);
        let group = &diff.groups[0];
        assert_eq!(
            group.added.iter().map(|e| &e.path).collect::<Vec<_>>(),
            ["a::h"]
        );
        assert_eq!(
            group.removed.iter().map(|e| &e.path).collect::<Vec<_>>(),
            ["a::g"]
        );
        assert_eq!(
            group.changed.iter().map(|e| &e.path).collect::<Vec<_>>(),
            ["a::f"]
        );
    }

    #[test]
    fn a_move_between_tiers_is_a_removal_and_an_addition() {
        let base = listing(&[(Tier::Internal, "a", "a::m::f", "pub(crate) fn f()")]);
        let head = listing(&[(Tier::Crate, "a", "a::m::f", "pub fn f()")]);
        let diff = diff(&base, &head);
        let tiers: Vec<_> = diff.groups.iter().map(|g| g.tier).collect();
        assert_eq!(tiers, [Tier::Crate, Tier::Internal]);
        assert_eq!(diff.groups[0].added.len(), 1);
        assert_eq!(diff.groups[1].removed.len(), 1);
    }

    #[test]
    fn shows_the_whole_group_or_the_context_of_each_change() {
        let paths = ["a::a", "a::b", "a::c", "a::d", "a::e", "a::f", "a::g"];
        let base: Vec<_> = paths.iter().map(|p| (Tier::User, "a", *p, "x")).collect();
        let mut head = base.clone();
        head[0].3 = "y";
        head[6].3 = "y";
        let diff = diff(&listing(&base), &listing(&head));
        let group = &diff.groups[0];
        assert_eq!(group.unchanged.len(), 5);
        let full = group.lines(None);
        assert_eq!(full.lines().count(), 9, "{full}");
        let short = group.lines(Some(1));
        assert_eq!(
            short.lines().collect::<Vec<_>>(),
            [
                "- a::a  x",
                "+ a::a  y",
                "  a::b  x",
                "...",
                "  a::f  x",
                "- a::g  x",
                "+ a::g  y",
            ]
        );
    }

    #[test]
    fn equal_listings_have_no_groups() {
        let base = listing(&[(Tier::Crate, "a", "a::f", "pub fn f()")]);
        assert!(diff(&base, &base).groups.is_empty());
    }
}
