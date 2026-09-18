//! Uses hidden by the compiler's format_args lowering.

use super::*;
use ra_ap_ide_db::famous_defs::FamousDefs;
use ra_ap_rustc_parse_format::{Count, ParseMode, Parser, Piece, Position};
use ra_ap_syntax::{
    AstToken,
    ast::{HasName, IsString},
};

type Captures<'db> = Vec<(String, TextRange, Option<hir::PathResolution<'db>>)>;

impl Collector<'_> {
    pub(super) fn collect_formatting(&mut self, node: &SyntaxNode, owner: &str) {
        let Some(format) = ast::FormatArgsExpr::cast(node.clone()) else {
            return;
        };
        let Some(string) = format
            .template()
            .and_then(|expr| format_string(&self.sema, expr))
        else {
            self.format_gap(
                owner,
                node,
                "format template could not be expanded to a string",
            );
            return;
        };
        let Ok(value) = string.value() else {
            self.format_gap(owner, node, "format string could not be decoded");
            return;
        };
        let Some(literal) = string.syntax().parent() else {
            self.format_gap(owner, node, "format string has no syntax owner");
            return;
        };
        let explicit: Vec<_> = format
            .args()
            .map(|arg| {
                (
                    arg.name()
                        .map(|name| name.text().trim_start_matches("r#").to_owned()),
                    arg.expr(),
                )
            })
            .collect();
        let start = string.syntax().text_range().start();
        let captures: Captures<'_> = self
            .sema
            .as_format_args_parts(&string)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(range, resolution)| {
                let relative = range.checked_sub(start)?;
                let name = string
                    .syntax()
                    .text()
                    .get(std::ops::Range::<usize>::from(relative))?;
                // The HIR helper also resolves explicit argument labels as
                // lexical names. Those labels denote the supplied expression.
                if explicit
                    .iter()
                    .any(|(label, _)| label.as_deref() == Some(name))
                {
                    return None;
                }
                Some((
                    name.to_owned(),
                    relative,
                    resolution.and_then(|resolution| match resolution {
                        Either::Left(resolution) => Some(resolution),
                        Either::Right(_) => None,
                    }),
                ))
            })
            .collect();
        for (name, range, resolution) in &captures {
            let (target, class) = match resolution {
                Some(hir::PathResolution::Local(_)) => (Some(owner.to_owned()), "local_binding"),
                Some(hir::PathResolution::ConstParam(_)) => {
                    (Some(owner.to_owned()), "generic_parameter")
                }
                Some(hir::PathResolution::Def(definition)) => {
                    (Some(self.definition(*definition)), "semantic")
                }
                Some(hir::PathResolution::SelfType(implementation)) => {
                    (Some(self.implementation_owner(*implementation)), "semantic")
                }
                _ => (None, "unresolved"),
            };
            self.emit_format_use(
                owner,
                target,
                "value",
                &literal,
                Some(*range),
                Some(name),
                class,
                if class == "unresolved" {
                    "captured formatting name could not be resolved"
                } else {
                    "captured formatting argument"
                },
            );
        }
        let style = string.quote_offsets().and_then(|offsets| {
            let prefix = usize::from(offsets.quotes.0.len()) - 1;
            (prefix != 0).then(|| prefix - 1)
        });
        let mut parser = Parser::new(
            &value,
            style,
            Some(string.text().to_owned()),
            false,
            ParseMode::Format,
        );
        let arguments: Vec<_> = parser
            .by_ref()
            .filter_map(|piece| match piece {
                Piece::NextArgument(argument) => Some(argument),
                Piece::Lit(_) => None,
            })
            .collect();
        if !parser.errors.is_empty() {
            self.format_gap(
                owner,
                &literal,
                "format string parser reported invalid syntax",
            );
            return;
        }
        for argument in arguments {
            // Width and precision borrow counts; they do not dispatch fmt.
            for count in [&argument.format.width, &argument.format.precision] {
                let position = match count {
                    Count::CountIsName(name, _) => Some(Position::ArgumentNamed(name)),
                    Count::CountIsParam(index) | Count::CountIsStar(index) => {
                        Some(Position::ArgumentIs(*index))
                    }
                    _ => None,
                };
                if position.as_ref().is_some_and(|position| {
                    argument_type(&self.sema, position, &explicit, &captures).is_none()
                }) {
                    self.format_gap(
                        owner,
                        &literal,
                        "format width or precision argument is unavailable",
                    );
                }
            }
            let trait_name = match argument.format.ty {
                "" => "Display",
                "?" => "Debug",
                "e" => "LowerExp",
                "E" => "UpperExp",
                "o" => "Octal",
                "p" => "Pointer",
                "b" => "Binary",
                "x" => "LowerHex",
                "X" => "UpperHex",
                _ => {
                    self.format_gap(owner, &literal, "unrecognized formatting trait");
                    continue;
                }
            };
            let ty = argument_type(&self.sema, &argument.position, &explicit, &captures);
            let method = ty.and_then(|ty| {
                if ty.contains_unknown() {
                    return None;
                }
                let (trait_, method) = formatting_trait(&self.sema, self.root_crate, trait_name)?;
                if !ty.impls_trait(self.db, trait_, &[]) {
                    return None;
                }
                self.sema
                    .resolve_trait_impl_method(ty.clone(), trait_, method, [ty])
            });
            let target = method.map(|method| self.definition(method.into()));
            let class = if target.is_some() {
                "semantic"
            } else {
                "unresolved"
            };
            let reason = if target.is_some() {
                format!("implicit {trait_name}::fmt formatting dispatch")
            } else {
                format!("implicit {trait_name}::fmt formatting dispatch could not be resolved")
            };
            self.emit_format_use(
                owner,
                target,
                "operator",
                &literal,
                Some(TextRange::new(
                    (argument.position_span.start as u32).into(),
                    (argument.position_span.end as u32).into(),
                )),
                None,
                class,
                &reason,
            );
        }
    }

    fn format_gap(&mut self, owner: &str, node: &SyntaxNode, reason: &str) {
        let location = self
            .source(node)
            .map(|(source, _)| format!("{}:{}", source.file, source.line))
            .unwrap_or_else(|| owner.to_owned());
        self.snapshot
            .limitations
            .push(format!("{location}: {reason}"));
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_format_use(
        &mut self,
        owner: &str,
        target: Option<String>,
        kind: &str,
        literal: &SyntaxNode,
        relative: Option<TextRange>,
        spelling: Option<&str>,
        resolution: &str,
        reason: &str,
    ) {
        let previous = self.snapshot.uses.len();
        self.emit(owner, target, kind, literal, resolution, Some(reason));
        if self.snapshot.uses.len() == previous {
            return;
        }
        let usage = self.snapshot.uses.last_mut().unwrap();
        if let Some(spelling) = spelling {
            usage.spelling = spelling.to_owned();
        }
        // String-token offsets include the quotes and account for escapes. An
        // exactly mapped literal preserves its internal line offsets too.
        if let Some(relative) = relative
            && let Some(original) = self.sema.original_range_opt(literal)
            && original.range.len() == literal.text_range().len()
        {
            let text = literal.text().to_string();
            let offset = usize::from(relative.start()).min(text.len());
            usage.source.line += text.as_bytes()[..offset]
                .iter()
                .filter(|&&byte| byte == b'\n')
                .count();
        }
    }
}

fn format_string(sema: &Semantics<'_, RootDatabase>, mut expr: ast::Expr) -> Option<ast::String> {
    for _ in 0..128 {
        match expr {
            ast::Expr::Literal(literal) => {
                return match literal.kind() {
                    ast::LiteralKind::String(string) => Some(string),
                    _ => None,
                };
            }
            ast::Expr::MacroExpr(macro_) => {
                let call = macro_.macro_call()?;
                let expanded = sema.expand(sema.to_def(&call)?);
                if expanded.err.is_some() {
                    return None;
                }
                expr = ast::Expr::cast(expanded.value)?;
            }
            _ => return None,
        }
    }
    None
}

fn argument_type<'db>(
    sema: &Semantics<'db, RootDatabase>,
    position: &Position<'_>,
    explicit: &[(Option<String>, Option<ast::Expr>)],
    captures: &Captures<'db>,
) -> Option<hir::Type<'db>> {
    let expression = match position {
        Position::ArgumentIs(index) | Position::ArgumentImplicitlyIs(index) => {
            Some(&explicit.get(*index)?.1)
        }
        Position::ArgumentNamed(name) => explicit
            .iter()
            .find(|(label, _)| label.as_deref() == Some(*name))
            .map(|(_, expr)| expr),
    };
    if let Some(expression) = expression {
        return Some(sema.type_of_expr(expression.as_ref()?)?.original);
    }
    let Position::ArgumentNamed(name) = position else {
        return None;
    };
    let resolution = captures.iter().find(|(capture, _, _)| capture == name)?.2?;
    Some(match resolution {
        hir::PathResolution::Local(local) => local.ty(sema.db),
        hir::PathResolution::ConstParam(param) => param.ty(sema.db),
        hir::PathResolution::Def(hir::ModuleDef::Const(value)) => value.ty(sema.db),
        hir::PathResolution::Def(hir::ModuleDef::Static(value)) => value.ty(sema.db),
        hir::PathResolution::Def(hir::ModuleDef::Function(value)) => value.ty(sema.db),
        hir::PathResolution::Def(hir::ModuleDef::EnumVariant(value)) => {
            value.constructor_ty(sema.db)
        }
        hir::PathResolution::Def(hir::ModuleDef::Adt(hir::Adt::Struct(value))) => {
            value.constructor_ty(sema.db)
        }
        hir::PathResolution::SelfType(implementation) => implementation.self_ty(sema.db),
        _ => return None,
    })
}

fn formatting_trait(
    sema: &Semantics<'_, RootDatabase>,
    krate: hir::Crate,
    name: &str,
) -> Option<(hir::Trait, hir::Function)> {
    let db = sema.db;
    let core = FamousDefs(sema, krate).core()?;
    let fmt = core
        .root_module(db)
        .children(db)
        .find(|module| module.name(db).is_some_and(|name| name.as_str() == "fmt"))?;
    let trait_ = fmt
        .declarations(db)
        .into_iter()
        .find_map(|item| match item {
            hir::ModuleDef::Trait(trait_) if trait_.name(db).as_str() == name => Some(trait_),
            _ => None,
        })?;
    let method = trait_.items(db).into_iter().find_map(|item| match item {
        hir::AssocItem::Function(function) if function.name(db).as_str() == "fmt" => Some(function),
        _ => None,
    })?;
    Some((trait_, method))
}
