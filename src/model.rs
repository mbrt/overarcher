use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize)]
pub struct Source {
    pub file: String,
    pub line: usize,
}

#[derive(Clone, Serialize)]
pub struct Element {
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
    pub kind: String,
    pub source: Option<Source>,
}

#[derive(Clone, Serialize)]
pub struct ActualUse {
    pub from: String,
    pub to: Option<String>,
    pub kind: String,
    pub spelling: String,
    pub member: Option<String>,
    pub target_member: Option<String>,
    pub source: Source,
    pub resolution: String,
}

#[derive(Clone, Default, Serialize)]
pub struct Snapshot {
    pub elements: BTreeMap<String, Element>,
    pub uses: Vec<ActualUse>,
    pub limitations: Vec<String>,
}

#[derive(Serialize)]
pub struct Exclusions {
    pub patterns: Vec<String>,
    pub matched_roots: Vec<String>,
    pub removed_elements: usize,
    pub removed_observations: usize,
}

#[derive(Serialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub evidence: Vec<usize>,
}

/// External boundaries captured before focus. Directional disclosure is view state,
/// independent from expanding the contents of a retained component.
#[derive(Clone, Serialize)]
pub struct Context {
    pub scope: String,
    pub boundary_nodes: BTreeSet<String>,
    pub incoming: BTreeSet<String>,
    pub outgoing: BTreeSet<String>,
    pub open: BTreeSet<String>,
    pub dismissed: BTreeSet<String>,
}

#[derive(Serialize)]
pub struct Level {
    pub scope: String,
    pub kinds: Option<Vec<String>>,
    pub context: Option<Context>,
    pub view_removed: BTreeSet<String>,
    pub roots: Vec<String>,
    pub nodes: Vec<String>,
    pub expanded: BTreeSet<String>,
    pub links: Vec<Link>,
    pub hidden_uses: Vec<usize>,
    pub unresolved_uses: Vec<usize>,
}

impl Snapshot {
    // Kind selection changes boxes, never source observations. Keep the hierarchy
    // and any ancestors needed to reach a selected kind.
    pub fn kind_elements(&self, kinds: Option<&[String]>) -> BTreeSet<String> {
        let mut allowed = BTreeSet::new();
        for element in self.elements.values() {
            if kinds.is_none_or(|kinds| {
                matches!(
                    element.kind.as_str(),
                    "workspace" | "package" | "crate" | "module"
                ) || kinds.contains(&element.kind)
            }) {
                let mut current = Some(element.id.as_str());
                while let Some(id) = current {
                    if !allowed.insert(id.to_string()) {
                        break;
                    }
                    current = self.elements.get(id).and_then(|n| n.parent.as_deref());
                }
            }
        }
        allowed
    }

    pub fn insert(
        &mut self,
        id: &str,
        parent: Option<&str>,
        name: &str,
        kind: &str,
        source: Option<Source>,
    ) {
        self.elements.insert(
            id.into(),
            Element {
                id: id.into(),
                parent: parent.map(str::to_owned),
                name: name.into(),
                kind: kind.into(),
                source,
            },
        );
    }

    pub fn children(&self, scope: &str) -> Vec<String> {
        self.elements
            .values()
            .filter(|n| n.parent.as_deref() == Some(scope))
            .map(|n| n.id.clone())
            .collect()
    }

    pub fn exclude(&mut self, patterns: &[String]) -> Exclusions {
        let matched: BTreeSet<_> =
            self.elements
                .values()
                .filter(|node| {
                    node.id != "workspace"
                        && patterns.iter().any(|pattern| {
                            wildcard_matches(pattern, &node.name)
                                || wildcard_matches(pattern, &node.id)
                                || node.id.match_indices("::").any(|(index, _)| {
                                    wildcard_matches(pattern, &node.id[index + 2..])
                                })
                        })
                })
                .map(|node| node.id.clone())
                .collect();

        let has_matching_ancestor = |id: &str| {
            let mut parent = self.elements[id].parent.as_deref();
            while let Some(id) = parent {
                if matched.contains(id) {
                    return true;
                }
                parent = self
                    .elements
                    .get(id)
                    .and_then(|node| node.parent.as_deref());
            }
            false
        };
        let matched_roots = matched
            .iter()
            .filter(|id| !has_matching_ancestor(id))
            .cloned()
            .collect();
        let removed: BTreeSet<_> = self
            .elements
            .keys()
            .filter(|id| matched.contains(*id) || has_matching_ancestor(id))
            .cloned()
            .collect();
        let observations_before = self.uses.len();
        // Filter evidence before aggregation so excluded uses cannot reappear as context edges.
        self.uses.retain(|usage| {
            !std::iter::once(usage.from.as_str())
                .chain(usage.member.as_deref())
                .chain(usage.to.as_deref())
                .chain(usage.target_member.as_deref())
                .any(|id| removed.contains(id))
        });
        self.elements.retain(|id, _| !removed.contains(id));
        Exclusions {
            patterns: patterns.to_vec(),
            matched_roots,
            removed_elements: removed.len(),
            removed_observations: observations_before - self.uses.len(),
        }
    }

    pub fn contains(&self, scope: &str, id: &str) -> bool {
        let mut current = Some(id);
        while let Some(id) = current {
            if id == scope {
                return true;
            }
            current = self.elements.get(id).and_then(|n| n.parent.as_deref());
        }
        false
    }

    pub fn select(&self, selector: &str, scope: &str) -> Result<String, String> {
        for candidate in [selector.to_string(), format!("package:{selector}")] {
            if self.elements.contains_key(&candidate) && self.contains(scope, &candidate) {
                return Ok(candidate);
            }
        }
        let matches: Vec<_> = self
            .elements
            .values()
            .filter(|n| {
                self.contains(scope, &n.id)
                    && (n.name == selector || n.id.ends_with(&format!("::{selector}")))
            })
            .collect();
        match matches.as_slice() {
            [node] => Ok(node.id.clone()),
            [] => Err(format!(
                "no element {selector:?} in {scope}; use a name or ID from the displayed blocks"
            )),
            _ => Err(format!(
                "ambiguous element {selector:?}; use an exact ID, for example:\n{}",
                matches
                    .iter()
                    .take(8)
                    .map(|n| format!("  {}", n.id))
                    .collect::<Vec<_>>()
                    .join("\n")
            )),
        }
    }

    fn bucket(&self, id: &str, scope: &str, visible: &BTreeSet<String>) -> String {
        if id == scope {
            return "@self".into();
        }
        let mut current = id;
        while let Some(element) = self.elements.get(current) {
            if current == scope {
                return "@self".into();
            }
            if visible.contains(current) {
                return current.into();
            }
            match element.parent.as_deref() {
                Some(parent) => current = parent,
                None => break,
            }
        }
        "@outside".into()
    }

    pub fn level(&self, scope: &str, expand: &[String]) -> Result<Level, String> {
        self.level_with_kinds(scope, expand, None)
    }

    pub fn level_with_kinds(
        &self,
        scope: &str,
        expand: &[String],
        kinds: Option<&[String]>,
    ) -> Result<Level, String> {
        if !self.elements.contains_key(scope) {
            return Err(format!(
                "unknown level {scope:?}; use a name or ID from the displayed blocks"
            ));
        }
        let allowed = self.kind_elements(kinds);
        if !allowed.contains(scope) {
            return Err(format!("selected level {scope:?} is hidden by --kinds"));
        }
        let children = |id: &str| {
            self.children(id)
                .into_iter()
                .filter(|id| allowed.contains(id))
                .collect::<Vec<_>>()
        };
        let mut expanded = BTreeSet::new();
        for selector in expand {
            let id = self.select(selector, scope)?;
            if !allowed.contains(&id) {
                return Err(format!("expanded element {id:?} is hidden by --kinds"));
            }
            if self.children(&id).is_empty() {
                return Err(format!("{id} has no children to expand"));
            }
            let mut current = id.as_str();
            while current != scope {
                if !children(current).is_empty() {
                    expanded.insert(current.to_string());
                }
                current = self.elements[current].parent.as_deref().unwrap();
            }
        }
        let mut visible: BTreeSet<String> = children(scope).into_iter().collect();
        for id in &expanded {
            visible.extend(children(id));
        }
        // Expanded ancestors remain visible as groups; all other nodes stay collapsed.
        let mut result = Level {
            scope: scope.into(),
            kinds: kinds.map(<[String]>::to_vec),
            context: None,
            view_removed: BTreeSet::new(),
            roots: children(scope),
            nodes: visible.iter().cloned().collect(),
            expanded,
            links: Vec::new(),
            hidden_uses: Vec::new(),
            unresolved_uses: Vec::new(),
        };
        for (index, actual_use) in self.uses.iter().enumerate() {
            let from_id = actual_use
                .member
                .as_deref()
                .filter(|id| self.elements.contains_key(*id))
                .unwrap_or(&actual_use.from);
            let from = self.bucket(from_id, scope, &visible);
            let to = actual_use
                .target_member
                .as_deref()
                .or(actual_use.to.as_deref())
                .map(|id| self.bucket(id, scope, &visible));
            if from == "@outside" && to.as_deref().is_none_or(|id| id == "@outside") {
                continue;
            }
            let Some(to) = to else {
                result.unresolved_uses.push(index);
                continue;
            };
            if from == to && from != "@self" && !result.expanded.contains(&from) {
                result.hidden_uses.push(index);
                continue;
            }
            if let Some(link) = result
                .links
                .iter_mut()
                .find(|l| l.from == from && l.to == to && l.kind == actual_use.kind)
            {
                link.evidence.push(index);
            } else {
                result.links.push(Link {
                    from,
                    to,
                    kind: actual_use.kind.clone(),
                    evidence: vec![index],
                });
            }
        }
        Ok(result)
    }

    /// A missing starting-view boundary uses the nearest real sibling branch on
    /// the focused scope's containment path. This also defines direct --level.
    fn context_boundary(
        &self,
        scope: &str,
        endpoint: &str,
        boundaries: &BTreeSet<String>,
    ) -> String {
        let mut current = Some(endpoint);
        while let Some(id) = current {
            if boundaries.contains(id) {
                return id.into();
            }
            current = self
                .elements
                .get(id)
                .and_then(|node| node.parent.as_deref());
        }
        let mut current = endpoint;
        while let Some(parent) = self
            .elements
            .get(current)
            .and_then(|node| node.parent.as_deref())
        {
            if self.contains(parent, scope) {
                return current.into();
            }
            current = parent;
        }
        endpoint.into()
    }

    pub fn capture_context(&self, scope: &str, starting: &Level) -> Context {
        let mut boundary_nodes = starting
            .context
            .as_ref()
            .map(|context| context.boundary_nodes.clone())
            .unwrap_or_default();
        // Current boxes supersede stale deeper boundaries. Retain other branches
        // as navigation context so a previous aggregate never becomes a dead end.
        boundary_nodes.retain(|id| {
            !self.contains(&starting.scope, id)
                && !starting.nodes.iter().any(|node| self.contains(node, id))
        });
        boundary_nodes.extend(starting.nodes.iter().cloned());
        boundary_nodes.insert(starting.scope.clone());
        // The workspace itself is never an external component boundary.
        boundary_nodes.remove("workspace");
        let mut incoming = BTreeSet::new();
        let mut outgoing = BTreeSet::new();
        for usage in &self.uses {
            let from = usage
                .member
                .as_deref()
                .filter(|id| self.elements.contains_key(*id))
                .unwrap_or(&usage.from);
            let Some(to) = usage.target_member.as_deref().or(usage.to.as_deref()) else {
                continue;
            };
            let inside_from = self.contains(scope, from);
            let inside_to = self.contains(scope, to);
            if inside_from == inside_to {
                continue;
            }
            let target = if inside_from { to } else { from };
            let boundary = self.context_boundary(scope, target, &boundary_nodes);
            if inside_from {
                outgoing.insert(boundary);
            } else {
                incoming.insert(boundary);
            }
        }
        boundary_nodes.extend(incoming.iter().chain(&outgoing).cloned());
        Context {
            scope: scope.into(),
            boundary_nodes,
            incoming,
            outgoing,
            open: BTreeSet::new(),
            dismissed: BTreeSet::new(),
        }
    }

    pub fn context_level(
        &self,
        context: Context,
        expand: &[String],
        kinds: Option<&[String]>,
    ) -> Result<Level, String> {
        self.context_level_with_removals(context, expand, kinds, &BTreeSet::new())
    }

    /// Remove displayed subtrees without deleting their source observations.
    pub fn context_level_with_removals(
        &self,
        mut context: Context,
        expand: &[String],
        kinds: Option<&[String]>,
        view_removed: &BTreeSet<String>,
    ) -> Result<Level, String> {
        context
            .open
            .retain(|side| !context.dismissed.contains(side));
        let scope = &context.scope;
        let omitted = |id: &str| view_removed.iter().any(|root| self.contains(root, id));
        let allowed = self.kind_elements(kinds);
        if !self.elements.contains_key(scope) {
            return Err(format!("selected level {scope:?} was excluded"));
        }
        if !allowed.contains(scope) {
            return Err(format!("selected level {scope:?} is hidden by --kinds"));
        }
        let external: BTreeSet<_> = context
            .incoming
            .iter()
            .filter(|_| context.open.contains("incoming"))
            .chain(
                context
                    .outgoing
                    .iter()
                    .filter(|_| context.open.contains("outgoing")),
            )
            .filter(|id| !omitted(id))
            .cloned()
            .collect();
        let members: BTreeSet<_> = self
            .elements
            .keys()
            .filter(|id| {
                self.contains(scope, id) || external.iter().any(|root| self.contains(root, id))
            })
            .cloned()
            .collect();
        let mut navigable = members.clone();
        let mut external_roots = BTreeSet::new();
        for root in &external {
            let mut current = self.elements.get(root).map(|node| node.id.as_str());
            while let Some(id) = current {
                if id == scope || omitted(id) {
                    break;
                }
                navigable.insert(id.to_string());
                if allowed.contains(id) {
                    external_roots.insert(id.to_string());
                    break;
                }
                current = self.elements[id].parent.as_deref();
            }
        }
        let children = |id: &str| {
            self.children(id)
                .into_iter()
                .filter(|child| {
                    child != scope
                        && !omitted(child)
                        && allowed.contains(child)
                        && navigable.contains(child)
                        && !external_roots.contains(child)
                })
                .collect::<Vec<_>>()
        };
        let mut expanded = BTreeSet::new();
        for selector in expand {
            let id = self.select(selector, "workspace")?;
            if omitted(&id)
                || context.dismissed.iter().any(|side| {
                    let roots = if side == "incoming" {
                        &context.incoming
                    } else {
                        &context.outgoing
                    };
                    roots.iter().any(|root| self.contains(root, &id)) && !navigable.contains(&id)
                })
            {
                continue;
            }
            if !allowed.contains(&id) || !navigable.contains(&id) {
                return Err(format!(
                    "expanded element {id:?} is hidden or outside the focused contents and open context"
                ));
            }
            if self.children(&id).is_empty() {
                return Err(format!("{id} has no children to expand"));
            }
            let mut current = id.as_str();
            while current != scope {
                if !children(current).is_empty() {
                    expanded.insert(current.to_string());
                }
                if external_roots.contains(current) {
                    break;
                }
                current = self.elements[current]
                    .parent
                    .as_deref()
                    .ok_or("expansion has no displayed boundary")?;
            }
        }
        let mut roots: BTreeSet<_> = children(scope).into_iter().collect();
        roots.extend(external_roots.iter().cloned());
        let mut visible = roots.clone();
        for id in &expanded {
            visible.extend(children(id));
        }
        let mut result = Level {
            scope: scope.clone(),
            kinds: kinds.map(<[String]>::to_vec),
            context: Some(context.clone()),
            view_removed: view_removed.clone(),
            roots: Vec::new(),
            nodes: visible.iter().cloned().collect(),
            expanded,
            links: Vec::new(),
            hidden_uses: Vec::new(),
            unresolved_uses: Vec::new(),
        };
        let inside_bucket = |id: &str| self.bucket(id, scope, &visible);
        let outside_bucket = |id: &str| {
            let mut current = Some(id);
            while let Some(id) = current {
                if id != scope && visible.contains(id) {
                    return Some(id.to_string());
                }
                current = self
                    .elements
                    .get(id)
                    .and_then(|node| node.parent.as_deref());
            }
            None
        };
        for (index, usage) in self.uses.iter().enumerate() {
            let source = usage
                .member
                .as_deref()
                .filter(|id| self.elements.contains_key(*id))
                .unwrap_or(&usage.from);
            let inside_from = self.contains(scope, source);
            let target = usage.target_member.as_deref().or(usage.to.as_deref());
            let inside_to = target.is_some_and(|id| self.contains(scope, id));
            if (!inside_from && inside_to && context.dismissed.contains("incoming"))
                || (inside_from
                    && !inside_to
                    && target.is_some()
                    && context.dismissed.contains("outgoing"))
            {
                continue;
            }
            if !inside_from && !inside_to && !members.contains(source) {
                continue;
            }
            let from = if inside_from {
                inside_bucket(source)
            } else if inside_to && !context.open.contains("incoming") {
                "@incoming".into()
            } else if let Some(id) = outside_bucket(source) {
                id
            } else if inside_to {
                "@incoming".into()
            } else {
                continue;
            };
            let Some(target) = target else {
                result.unresolved_uses.push(index);
                continue;
            };
            let to = if inside_to {
                inside_bucket(target)
            } else if inside_from && !context.open.contains("outgoing") {
                "@outgoing".into()
            } else if let Some(id) = outside_bucket(target) {
                id
            } else if inside_from {
                "@outgoing".into()
            } else {
                continue;
            };
            // External-only observations remain within revealed components.
            if !inside_from && !inside_to && !members.contains(target) {
                continue;
            }
            if from == to && from != "@self" && !result.expanded.contains(&from) {
                result.hidden_uses.push(index);
                continue;
            }
            if let Some(link) = result
                .links
                .iter_mut()
                .find(|link| link.from == from && link.to == to && link.kind == usage.kind)
            {
                link.evidence.push(index);
            } else {
                result.links.push(Link {
                    from,
                    to,
                    kind: usage.kind.clone(),
                    evidence: vec![index],
                });
            }
        }
        for (side, ids) in [
            ("incoming", &context.incoming),
            ("outgoing", &context.outgoing),
        ] {
            if !context.dismissed.contains(side)
                && ids.iter().any(|id| self.elements.contains_key(id))
            {
                roots.insert(format!("@{side}"));
            }
        }
        if result
            .links
            .iter()
            .any(|link| link.from == "@self" || link.to == "@self")
        {
            roots.insert("@self".into());
        }
        result.roots = roots.into_iter().collect();
        Ok(result)
    }
}

/// Match a whole name or path: `*` spans any characters and `?` spans one character.
fn wildcard_matches(pattern: &str, value: &str) -> bool {
    let value: Vec<_> = value.chars().collect();
    let mut matched = vec![false; value.len() + 1];
    matched[0] = true;
    for token in pattern.chars() {
        if token == '*' {
            for index in 1..matched.len() {
                matched[index] |= matched[index - 1];
            }
        } else {
            for index in (1..matched.len()).rev() {
                matched[index] = matched[index - 1] && (token == '?' || token == value[index - 1]);
            }
            matched[0] = false;
        }
    }
    matched[value.len()]
}
