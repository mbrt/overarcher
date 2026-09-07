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

/// Captured before collapsing a dependency view. Expansion never recomputes this set.
#[derive(Clone, Serialize)]
pub struct Dependencies {
    pub selected: String,
    pub components: BTreeSet<String>,
    pub starting_scope: String,
    pub starting_expanded: BTreeSet<String>,
}

#[derive(Serialize)]
pub struct Level {
    pub scope: String,
    pub kinds: Option<Vec<String>>,
    pub dependencies: Option<Dependencies>,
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
            dependencies: None,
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

    pub fn capture_dependencies(
        &self,
        level: &Level,
        selector: &str,
    ) -> Result<Dependencies, String> {
        let selected = self.select(selector, "workspace")?;
        let visible = level.nodes.iter().cloned().collect();
        if selected != level.scope && !level.nodes.contains(&selected) {
            return Err(format!(
                "dependency selection {selected:?} is not displayed; use --level/--expand to show it first"
            ));
        }
        let mut components = BTreeSet::from([selected.clone()]);
        for usage in &self.uses {
            let from = usage
                .member
                .as_deref()
                .filter(|id| self.elements.contains_key(*id))
                .unwrap_or(&usage.from);
            let Some(to) = usage.target_member.as_deref().or(usage.to.as_deref()) else {
                continue;
            };
            if !self.contains(&selected, from) || self.contains(&selected, to) {
                continue;
            }
            let boundary = self.bucket(to, &level.scope, &visible);
            components.insert(if boundary == "@self" {
                level.scope.clone()
            } else {
                boundary
            });
        }
        Ok(Dependencies {
            selected,
            components,
            starting_scope: level.scope.clone(),
            starting_expanded: level.expanded.clone(),
        })
    }

    pub fn dependency_level(
        &self,
        dependencies: Dependencies,
        expand: &[String],
        kinds: Option<&[String]>,
    ) -> Result<Level, String> {
        let allowed = self.kind_elements(kinds);
        let members: BTreeSet<_> = self
            .elements
            .keys()
            .filter(|id| {
                dependencies
                    .components
                    .iter()
                    .any(|root| self.contains(root, id))
            })
            .cloned()
            .collect();
        // When a captured leaf kind is hidden, retain its uses in a containing box.
        // Membership still consists only of the captured subtrees, not its siblings.
        let mut roots = BTreeSet::new();
        let mut navigable = members.clone();
        for root in &dependencies.components {
            if root == "@outside" {
                roots.insert(root.clone());
                continue;
            }
            let mut current = self.elements.get(root).map(|element| element.id.as_str());
            while let Some(id) = current {
                navigable.insert(id.to_string());
                if allowed.contains(id) {
                    roots.insert(id.to_string());
                    break;
                }
                current = self.elements[id].parent.as_deref();
            }
        }
        let children = |id: &str| {
            self.children(id)
                .into_iter()
                .filter(|child| {
                    allowed.contains(child) && navigable.contains(child) && !roots.contains(child)
                })
                .collect::<Vec<_>>()
        };
        let mut expanded = BTreeSet::new();
        for selector in expand {
            let id = self.select(selector, "workspace")?;
            if !navigable.contains(&id) || !allowed.contains(&id) {
                return Err(format!(
                    "expanded element {id:?} is outside the captured dependency components or hidden by --kinds"
                ));
            }
            if self.children(&id).is_empty() {
                return Err(format!("{id} has no children to expand"));
            }
            let mut current = id.as_str();
            loop {
                if !children(current).is_empty() {
                    expanded.insert(current.to_string());
                }
                if roots.contains(current) {
                    break;
                }
                current = self.elements[current]
                    .parent
                    .as_deref()
                    .ok_or("expansion is outside the captured dependency components")?;
            }
        }
        let mut visible: BTreeSet<_> = roots
            .iter()
            .filter(|id| !id.starts_with('@'))
            .cloned()
            .collect();
        for id in &expanded {
            visible.extend(children(id));
        }
        let mut result = Level {
            scope: dependencies.starting_scope.clone(),
            kinds: kinds.map(<[String]>::to_vec),
            dependencies: Some(dependencies.clone()),
            roots: roots.into_iter().collect(),
            nodes: visible.iter().cloned().collect(),
            expanded,
            links: Vec::new(),
            hidden_uses: Vec::new(),
            unresolved_uses: Vec::new(),
        };
        let bucket = |id: &str| {
            let mut current = Some(id);
            while let Some(id) = current {
                if visible.contains(id) {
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
            let from_id = usage
                .member
                .as_deref()
                .filter(|id| self.elements.contains_key(*id))
                .unwrap_or(&usage.from);
            if !members.contains(from_id) {
                continue;
            }
            let Some(from) = bucket(from_id) else {
                continue;
            };
            let Some(target) = usage.target_member.as_deref().or(usage.to.as_deref()) else {
                result.unresolved_uses.push(index);
                continue;
            };
            let to = if members.contains(target) {
                bucket(target)
            } else if dependencies.components.contains("@outside")
                && self.contains(&dependencies.selected, from_id)
                && !self.contains(&dependencies.starting_scope, target)
            {
                Some("@outside".into())
            } else {
                None
            };
            let Some(to) = to else {
                continue;
            };
            if from == to && !result.expanded.contains(&from) {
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
