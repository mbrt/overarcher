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
                return Some(definition_range.start() >= call_range.end());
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
