use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Serialize)]
pub struct Source {
    pub file: String,
    pub line: usize,
}

#[derive(Serialize)]
pub struct Element {
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
    pub kind: String,
    pub source: Option<Source>,
}

#[derive(Serialize)]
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

#[derive(Default, Serialize)]
pub struct Snapshot {
    pub elements: BTreeMap<String, Element>,
    pub uses: Vec<ActualUse>,
    pub limitations: Vec<String>,
}

#[derive(Serialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub evidence: Vec<usize>,
}

#[derive(Serialize)]
pub struct Level {
    pub scope: String,
    pub children: Vec<String>,
    pub links: Vec<Link>,
    pub hidden_uses: Vec<usize>,
    pub unresolved_uses: Vec<usize>,
}

impl Snapshot {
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

    fn bucket(&self, id: &str, scope: &str) -> String {
        if id == scope {
            return "@self".into();
        }
        let mut current = id;
        while let Some(element) = self.elements.get(current) {
            if element.parent.as_deref() == Some(scope) {
                return current.into();
            }
            match element.parent.as_deref() {
                Some(parent) => current = parent,
                None => break,
            }
        }
        "@outside".into()
    }

    pub fn level(&self, scope: &str) -> Result<Level, String> {
        if !self.elements.contains_key(scope) {
            return Err(format!(
                "unknown level {scope:?}; run without --level to list IDs"
            ));
        }
        let mut result = Level {
            scope: scope.into(),
            children: self
                .elements
                .values()
                .filter(|n| n.parent.as_deref() == Some(scope))
                .map(|n| n.id.clone())
                .collect(),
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
            let from = self.bucket(from_id, scope);
            let to = actual_use
                .target_member
                .as_deref()
                .or(actual_use.to.as_deref())
                .map(|id| self.bucket(id, scope));
            if from == "@outside" && to.as_deref().is_none_or(|id| id == "@outside") {
                continue;
            }
            let Some(to) = to else {
                result.unresolved_uses.push(index);
                continue;
            };
            if from == to && from != "@self" {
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
}
