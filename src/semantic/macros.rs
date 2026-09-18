//! Reject lexical macro contexts the pinned analyzer cannot resolve faithfully.

use super::*;
use ra_ap_hir_expand::name::AsName;

impl Collector<'_> {
    /// Run before resolving the call or visiting its expansion. Version 0.0.352
    /// can use a scope's last legacy macro even for an earlier invocation; the
    /// resulting expansion and inferred types can both be wrong.
    pub(super) fn unsupported_lexical_macro(&self, call: &ast::MacroCall) -> Option<String> {
        let path = call.path()?;
        // Qualified paths resolve in the module namespace, not textual scope.
        if path.qualifier().is_some() || path.coloncolon_token().is_some() {
            return None;
        }
        let name = path.as_single_name_ref()?.as_name();
        let Some(scope) = self.sema.scope(call.syntax()) else {
            return Some("lexical macro scope unavailable".into());
        };
        let mut module = Some(scope.module());
        while let Some(current) = module {
            let candidates: HashSet<_> = current
                .legacy_macros(self.db)
                .into_iter()
                .filter(|candidate| candidate.name(self.db) == name)
                .collect();
            if candidates.len() > 1 {
                return Some(format!(
                    "unsupported lexical macro shadowing for `{}`: multiple active definitions in the nearest matching scope (rust-analyzer 0.0.352)",
                    name.as_str()
                ));
            }
            if let Some(candidate) = candidates.into_iter().next() {
                let Some(source) = self.sema.source(candidate) else {
                    return Some(format!(
                        "lexical macro definition source unavailable for `{}`",
                        name.as_str()
                    ));
                };
                let definition = source.value.either(
                    |value| value.syntax().clone(),
                    |value| value.syntax().clone(),
                );
                match self.lexical_definition_follows_call(&definition, call.syntax()) {
                    Some(true) => {
                        return Some(format!(
                            "unsupported lexical macro lookup for `{}`: a later definition can shadow an earlier imported or prelude macro (rust-analyzer 0.0.352)",
                            name.as_str()
                        ));
                    }
                    None => {
                        return Some(format!(
                            "lexical macro introduction order unavailable for `{}`",
                            name.as_str()
                        ));
                    }
                    Some(false) => {}
                }
                // A nearer definition hides outer scopes. Do not combine the
                // local macro with unrelated outer definitions of the name.
                return None;
            }
            // Function/closure scopes are often empty block modules. Their
            // containing module has the relevant active legacy declarations.
            module = current.parent(self.db);
        }
        None
    }

    fn lexical_definition_follows_call(
        &self,
        definition: &SyntaxNode,
        call: &SyntaxNode,
    ) -> Option<bool> {
        let call_frames = self.lexical_source_frames(call);
        for (file, definition_range) in self.lexical_source_frames(definition) {
            if let Some((_, call_range)) = call_frames.iter().find(|(other, _)| *other == file) {
                // Separate expansions can map to the same input span, notably
                // multiple derives on one item. Overlapping frames establish
                // neither lexical order; do not infer it from outer frames.
                return definition_follows_call(definition_range, *call_range);
            }
        }
        None
    }

    /// Preserve ordering within an expansion first, then lift through macro
    /// calls and out-of-line module declarations to a shared lexical source.
    fn lexical_source_frames(&self, node: &SyntaxNode) -> Vec<(hir::HirFileId, TextRange)> {
        let mut file = self.sema.hir_file_for(node);
        let mut frames = vec![(file, node.text_range())];
        let mut seen = HashSet::from([file]);
        while let Some(parent) = self.sema.find_parent_file(file) {
            file = parent.file_id;
            if !seen.insert(file) {
                break;
            }
            frames.push((file, parent.value.text_range()));
        }
        frames
    }
}

fn definition_follows_call(definition: TextRange, call: TextRange) -> Option<bool> {
    if definition.is_empty() || call.is_empty() {
        None
    } else if definition.end() <= call.start() {
        Some(false)
    } else if call.end() <= definition.start() {
        Some(true)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexical_order_requires_disjoint_nonempty_ranges() {
        let range = |start: u32, end: u32| TextRange::new(start.into(), end.into());
        for (definition, call, expected) in [
            ((0, 5), (10, 15), Some(false)),
            ((10, 15), (0, 5), Some(true)),
            ((0, 5), (5, 10), Some(false)),
            ((5, 10), (0, 5), Some(true)),
            ((0, 10), (0, 10), None),
            ((0, 10), (5, 15), None),
            ((5, 15), (0, 10), None),
            ((0, 15), (5, 10), None),
            ((5, 10), (0, 15), None),
            ((0, 0), (5, 10), None),
            ((5, 10), (0, 0), None),
            ((0, 0), (0, 0), None),
        ] {
            assert_eq!(
                definition_follows_call(range(definition.0, definition.1), range(call.0, call.1)),
                expected,
                "definition {definition:?}, call {call:?}"
            );
        }
    }
}
