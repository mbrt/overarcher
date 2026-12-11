//! Compares the listings of two revisions and renders them as Rust code.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

use serde::{Deserialize, Serialize};

use crate::listing::{Entries, Entry, Listing, Tier};

/// The interfaces of two revisions, for each tier and crate that changed.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Diff {
    pub groups: Vec<Group>,
}

/// One tier of one crate. It holds all its entries, so that a report can show
/// each changed item whole.
#[derive(Debug, Serialize, Deserialize)]
pub struct Group {
    pub tier: Tier,
    #[serde(rename = "crate")]
    pub krate: String,
    pub entries: BTreeMap<String, Change>,
}

/// An entry in the base revision, the head revision, or both.
#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub status: Status,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<Entry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Entry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Added,
    Removed,
    Changed,
    Unchanged,
}

impl Change {
    fn new(base: Option<&Entry>, head: Option<&Entry>) -> Self {
        // A container is not part of the tier, so it counts as absent. It
        // shows a change through its members.
        let status = match (
            base.filter(|entry| !entry.context),
            head.filter(|entry| !entry.context),
        ) {
            (None, None) => Status::Unchanged,
            (None, Some(_)) => Status::Added,
            (Some(_), None) => Status::Removed,
            (Some(b), Some(h)) if b.declaration != h.declaration => Status::Changed,
            _ => Status::Unchanged,
        };
        Change {
            status,
            base: base.cloned(),
            head: head.cloned(),
        }
    }

    /// The revision that places the entry: the head, or the base for an entry
    /// that the head removed.
    fn entry(&self) -> &Entry {
        self.head
            .as_ref()
            .or(self.base.as_ref())
            .expect("an entry of a revision")
    }
}

/// The changes from `base` to `head`. A path that moves to another tier is
/// removed from one tier and added to the other.
pub fn diff(base: &Listing, head: &Listing) -> Diff {
    let empty = Entries::new();
    let mut keys: Vec<_> = base.keys().chain(head.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut groups = Vec::new();
    for key in keys {
        let before = base.get(key).unwrap_or(&empty);
        let after = head.get(key).unwrap_or(&empty);
        let paths: HashSet<&String> = before.keys().chain(after.keys()).collect();
        let entries: BTreeMap<String, Change> = paths
            .into_iter()
            .map(|path| (path.clone(), Change::new(before.get(path), after.get(path))))
            .collect();
        if entries.values().any(|c| c.status != Status::Unchanged) {
            groups.push(Group {
                tier: key.0,
                krate: key.1.clone(),
                entries,
            });
        }
    }
    Diff { groups }
}

/// A diff that shows the whole of `listing`, with no change.
pub fn whole(listing: &Listing) -> Diff {
    let groups = listing
        .iter()
        .map(|((tier, krate), entries)| Group {
            tier: *tier,
            krate: krate.clone(),
            entries: entries
                .iter()
                .map(|(path, entry)| (path.clone(), Change::new(Some(entry), Some(entry))))
                .collect(),
        })
        .collect();
    Diff { groups }
}

impl Diff {
    /// Keeps only the groups of `tiers`.
    pub fn retain_tiers(&mut self, tiers: &[Tier]) {
        self.groups.retain(|group| tiers.contains(&group.tier));
    }

    /// One section for each tier, and in it one block of diff lines for each
    /// module. With `all`, the blocks show every item. Otherwise they show
    /// only the items that changed.
    fn sections(&self, all: bool) -> Vec<(Tier, Vec<(String, String)>)> {
        let mut sections: Vec<(Tier, Vec<(String, String)>)> = Vec::new();
        for group in &self.groups {
            let modules = Renderer::new(group).modules(all);
            match sections.last_mut() {
                Some((tier, blocks)) if *tier == group.tier => blocks.extend(modules),
                _ => sections.push((group.tier, modules)),
            }
        }
        sections.retain(|(_, blocks)| !blocks.is_empty());
        sections
    }

    /// The report as Markdown, with one `diff` block for each module.
    pub fn markdown(&self, title: &str, all: bool) -> String {
        let mut out = format!("# {title}\n\n");
        let sections = self.sections(all);
        if sections.is_empty() {
            out.push_str(if all {
                "No interfaces.\n"
            } else {
                "No interface changes.\n"
            });
        }
        for (tier, blocks) in sections {
            let _ = writeln!(out, "## {}\n", tier.title());
            for (module, lines) in blocks {
                let _ = writeln!(out, "### `{module}`\n\n```diff\n{lines}```\n");
            }
        }
        out
    }
}

/// Where an entry goes: in a module, or in the entry that contains it.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Place<'a> {
    Module(&'a str),
    Parent(&'a str),
}

/// Renders the entries of one group as Rust code.
struct Renderer<'a> {
    entries: &'a BTreeMap<String, Change>,
    /// The paths of the children of each place, in source order.
    children: HashMap<Place<'a>, Vec<&'a str>>,
    /// Whether each entry or one of its children changed.
    changed: HashMap<&'a str, bool>,
}

impl<'a> Renderer<'a> {
    fn new(group: &'a Group) -> Self {
        let entries = &group.entries;
        let mut siblings: HashMap<Place, Vec<&str>> = HashMap::new();
        for (path, change) in entries {
            let entry = change.entry();
            // An entry whose parent is not in the group goes to its module.
            let place = match entry.parent.as_deref() {
                Some(parent) if entries.contains_key(parent) => Place::Parent(parent),
                _ => Place::Module(&entry.module),
            };
            siblings.entry(place).or_default().push(path);
        }
        let children = siblings
            .into_iter()
            .map(|(key, paths)| (key, source_order(entries, paths)))
            .collect();
        let mut renderer = Renderer {
            entries,
            children,
            changed: HashMap::new(),
        };
        for path in entries.keys() {
            renderer.is_changed(path);
        }
        renderer
    }

    /// Reports whether the entry or one of its children changed.
    fn is_changed(&mut self, path: &'a str) -> bool {
        if let Some(changed) = self.changed.get(path) {
            return *changed;
        }
        let change = &self.entries[path];
        let children = self
            .children
            .get(&Place::Parent(path))
            .cloned()
            .unwrap_or_default();
        let mut changed = change.status != Status::Unchanged;
        for child in children {
            changed |= self.is_changed(child);
        }
        self.changed.insert(path, changed);
        changed
    }

    /// The diff lines of each module, in module order.
    fn modules(&self, all: bool) -> Vec<(String, String)> {
        let mut modules: Vec<&str> = self
            .children
            .keys()
            .filter_map(|place| match place {
                Place::Module(module) => Some(*module),
                Place::Parent(_) => None,
            })
            .collect();
        modules.sort();
        let mut blocks = Vec::new();
        for module in modules {
            let mut lines = String::new();
            for path in &self.children[&Place::Module(module)] {
                if all || self.changed[path] {
                    self.render(path, 0, &mut lines);
                }
            }
            if !lines.is_empty() {
                blocks.push((module.to_owned(), lines));
            }
        }
        blocks
    }

    fn render(&self, path: &str, depth: usize, out: &mut String) {
        let change = &self.entries[path];
        let indent = "    ".repeat(depth);
        let children = self.children.get(&Place::Parent(path));
        // The fields of a tuple struct have numbers for names.
        let tuple = children.is_some_and(|children| {
            children
                .iter()
                .all(|child| child.rsplit("::").next().is_some_and(is_number))
        });
        let (open, close) = match (children, tuple) {
            (None, _) => ("", ""),
            (Some(_), true) => ("(", ")"),
            (Some(_), false) => (" {", "}"),
        };
        let marker = match (change.status, &change.base, &change.head) {
            (Status::Added, _, _) | (_, None, Some(_)) => '+',
            (Status::Removed, _, _) | (_, Some(_), None) => '-',
            _ => ' ',
        };
        let line = |marker: char, declaration: &str| {
            // Each attribute goes on a line of its own, and a comment, such as
            // the name of a re-export, goes after the code.
            let (attributes, declaration) = split_attributes(declaration);
            let (code, comment) = match declaration.split_once(" // ") {
                Some((code, comment)) => (code, format!(" // {comment}")),
                None => (declaration, String::new()),
            };
            let mut lines = String::new();
            for attribute in attributes {
                lines.push_str(&format!("{marker} {indent}{attribute}\n"));
            }
            lines.push_str(&format!("{marker} {indent}{code}{open}{comment}\n"));
            lines
        };
        match (&change.base, &change.head, change.status) {
            (Some(base), Some(head), Status::Changed) => {
                out.push_str(&line('-', &base.declaration));
                out.push_str(&line('+', &head.declaration));
            }
            _ => out.push_str(&line(marker, &change.entry().declaration)),
        }
        if let Some(children) = children {
            for child in children {
                self.render(child, depth + 1, out);
            }
            let _ = writeln!(out, "{marker} {indent}{close}");
        }
    }
}

/// The attributes at the start of a declaration, and the rest of it.
fn split_attributes(declaration: &str) -> (Vec<&str>, &str) {
    let mut attributes = Vec::new();
    let mut rest = declaration;
    while rest.starts_with("#[") {
        let mut depth = 0;
        let end = rest.char_indices().find_map(|(i, c)| {
            match c {
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
            None
        });
        let Some(end) = end else {
            break;
        };
        attributes.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    (attributes, rest)
}

fn is_number(name: &str) -> bool {
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit())
}

/// The siblings in source order. The head gives the order. An entry that the
/// head removed goes after the sibling that it followed in the base.
fn source_order<'a>(entries: &'a BTreeMap<String, Change>, paths: Vec<&'a str>) -> Vec<&'a str> {
    let order = |path: &str, base: bool| {
        let change = &entries[path];
        let entry = if base { &change.base } else { &change.head };
        entry.as_ref().map(|entry| entry.order)
    };
    let mut ordered: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|path| order(path, false).is_some())
        .collect();
    ordered.sort_by_key(|path| (order(path, false), *path));
    let mut in_base: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|path| order(path, true).is_some())
        .collect();
    in_base.sort_by_key(|path| (order(path, true), *path));
    let mut anchor = 0;
    for path in in_base {
        match ordered.iter().position(|p| *p == path) {
            Some(position) => anchor = position + 1,
            None => {
                ordered.insert(anchor, path);
                anchor += 1;
            }
        }
    }
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(declaration: &str, parent: Option<&str>, order: u64) -> Entry {
        Entry {
            declaration: declaration.to_owned(),
            module: "a".to_owned(),
            parent: parent.map(str::to_owned),
            order,
            context: false,
        }
    }

    /// The impl block of `Store`, which only holds methods.
    fn block(order: u64) -> Entry {
        Entry {
            context: true,
            ..entry("impl Store", None, order)
        }
    }

    fn listing(entries: &[(&str, Entry)]) -> Listing {
        let entries = entries
            .iter()
            .map(|(path, entry)| (path.to_string(), entry.clone()))
            .collect();
        Listing::from([((Tier::User, "a".to_owned()), entries)])
    }

    #[test]
    fn shows_a_changed_item_whole_in_source_order() {
        let impl_ = Some("a::Store impl");
        let base = listing(&[
            ("a::Store", entry("pub struct Store", None, 1)),
            ("a::Store impl", block(2)),
            ("a::Store::put", entry("pub fn put(&self)", impl_, 3)),
            ("a::Store::get", entry("pub fn get(&self)", impl_, 4)),
            ("a::Other", entry("pub struct Other", None, 5)),
        ]);
        let head = listing(&[
            ("a::Store", entry("pub struct Store", None, 1)),
            ("a::Store impl", block(2)),
            ("a::Store::put", entry("pub fn put(&self)", impl_, 3)),
            ("a::Store::keys", entry("pub fn keys(&self)", impl_, 4)),
            ("a::Store::get", entry("pub fn get(&self)", impl_, 5)),
            ("a::Other", entry("pub struct Other", None, 6)),
        ]);
        let text = diff(&base, &head).markdown("Changes", false);
        let expected = [
            "# Changes",
            "",
            "## User interface",
            "",
            "### `a`",
            "",
            "```diff",
            "  impl Store {",
            "      pub fn put(&self)",
            "+     pub fn keys(&self)",
            "      pub fn get(&self)",
            "  }",
            "```",
            "",
        ];
        assert_eq!(text.lines().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn puts_a_removed_entry_where_it_was() {
        let base = listing(&[
            ("a::E", entry("pub enum E", None, 1)),
            ("a::E::A", entry("A", Some("a::E"), 2)),
            ("a::E::B", entry("B", Some("a::E"), 3)),
            ("a::E::C", entry("C", Some("a::E"), 4)),
        ]);
        let head = listing(&[
            ("a::E", entry("pub enum E", None, 1)),
            ("a::E::A", entry("A", Some("a::E"), 2)),
            ("a::E::C", entry("C = 3", Some("a::E"), 3)),
        ]);
        let text = diff(&base, &head).markdown("Changes", false);
        let lines: Vec<&str> = text.lines().skip(7).collect();
        let expected = [
            "  pub enum E {",
            "      A",
            "-     B",
            "-     C",
            "+     C = 3",
            "  }",
            "```",
            "",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn puts_each_attribute_on_a_line() {
        let base = listing(&[("a::E", entry("#[derive(Clone)] pub enum E", None, 1))]);
        let head = listing(&[(
            "a::E",
            entry(
                "#[derive(Clone, Debug)] #[non_exhaustive] pub enum E",
                None,
                1,
            ),
        )]);
        let text = diff(&base, &head).markdown("Changes", false);
        let lines: Vec<&str> = text.lines().skip(7).collect();
        let expected = [
            "- #[derive(Clone)]",
            "- pub enum E",
            "+ #[derive(Clone, Debug)]",
            "+ #[non_exhaustive]",
            "+ pub enum E",
            "```",
            "",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn an_item_that_joins_a_tier_is_added() {
        let base = listing(&[(
            "a::S",
            Entry {
                context: true,
                ..entry("pub struct S", None, 1)
            },
        )]);
        let head = listing(&[("a::S", entry("pub(crate) struct S", None, 1))]);
        let diff = diff(&base, &head);
        assert_eq!(diff.groups[0].entries["a::S"].status, Status::Added);
        let text = diff.markdown("Changes", false);
        assert!(text.contains("+ pub(crate) struct S\n"), "{text}");
    }

    #[test]
    fn a_container_alone_is_not_a_change() {
        let base = listing(&[("a::Store impl", block(1))]);
        let mut changed = block(1);
        changed.declaration = "impl<T> Store<T>".to_owned();
        let head = listing(&[("a::Store impl", changed)]);
        assert!(diff(&base, &head).groups.is_empty());
    }

    #[test]
    fn a_move_between_tiers_is_a_removal_and_an_addition() {
        let base = Listing::from([(
            (Tier::Internal, "a".to_owned()),
            Entries::from([("a::m::f".to_owned(), entry("pub(crate) fn f()", None, 1))]),
        )]);
        let head = Listing::from([(
            (Tier::Crate, "a".to_owned()),
            Entries::from([("a::m::f".to_owned(), entry("pub fn f()", None, 1))]),
        )]);
        let diff = diff(&base, &head);
        let tiers: Vec<_> = diff.groups.iter().map(|g| g.tier).collect();
        assert_eq!(tiers, [Tier::Crate, Tier::Internal]);
    }
}
