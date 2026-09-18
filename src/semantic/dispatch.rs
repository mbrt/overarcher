//! Calls introduced by language lowering and inferred expression adjustments.

use super::*;

type DispatchResult = Result<hir::Function, &'static str>;

impl Collector<'_> {
    pub(super) fn collect_dispatch(&mut self, node: &SyntaxNode, owner: &str) {
        if let Some(expr) = ast::ForExpr::cast(node.clone()) {
            let into_iter = expression_type(&self.sema, expr.iterable()).and_then(|ty| {
                resolve_lang_method(
                    &self.sema,
                    self.root_crate,
                    ty,
                    &[],
                    hir::LangItem::IntoIterIntoIter,
                )
            });
            self.emit_dispatch(owner, node, "IntoIterator::into_iter", into_iter);

            let next = expression_type(&self.sema, expr.iterable()).and_then(|ty| {
                let iterator = ty
                    .into_iterator_iter(self.db)
                    .ok_or("iterator associated type unavailable")?;
                resolve_lang_method(
                    &self.sema,
                    self.root_crate,
                    iterator,
                    &[],
                    hir::LangItem::IteratorNext,
                )
            });
            self.emit_dispatch(owner, node, "Iterator::next", next);
        }

        if let Some(expr) = ast::AwaitExpr::cast(node.clone()) {
            let into_future = expression_type(&self.sema, expr.expr()).and_then(|ty| {
                resolve_lang_method(
                    &self.sema,
                    self.root_crate,
                    ty,
                    &[],
                    hir::LangItem::IntoFutureIntoFuture,
                )
            });
            self.emit_dispatch(owner, node, "IntoFuture::into_future", into_future);
        }

        if let Some(expr) = ast::TryExpr::cast(node.clone()) {
            let target = try_target(&self.sema, &expr);
            let homogeneous = target.as_ref().is_ok_and(|(_, homogeneous)| *homogeneous);
            let conversion = (|| {
                let operand = expression_type(&self.sema, expr.expr())?;
                let residual =
                    try_associated_type(&self.sema, self.root_crate, &operand, "Residual")?;
                let (output, homogeneous) = target?;
                if homogeneous {
                    // New homogeneous try blocks use Residual::into_try_type,
                    // not the FromResidual conversion of functions/closures.
                    let value =
                        try_associated_type(&self.sema, self.root_crate, &output, "Output")?;
                    resolve_lang_method(
                        &self.sema,
                        self.root_crate,
                        residual,
                        &[value],
                        hir::LangItem::ResidualIntoTryType,
                    )
                } else {
                    resolve_lang_method(
                        &self.sema,
                        self.root_crate,
                        output,
                        &[residual],
                        hir::LangItem::TryTraitFromResidual,
                    )
                }
            })();
            self.emit_dispatch(
                owner,
                node,
                if homogeneous {
                    "Residual::into_try_type"
                } else {
                    "FromResidual::from_residual"
                },
                conversion,
            );
        }

        if let Some(block) = ast::BlockExpr::cast(node.clone())
            && block.try_block_modifier().is_some()
        {
            let from_output = expression_type(&self.sema, Some(block.into())).and_then(|ty| {
                resolve_lang_method(
                    &self.sema,
                    self.root_crate,
                    ty,
                    &[],
                    hir::LangItem::TryTraitFromOutput,
                )
            });
            self.emit_dispatch(owner, node, "Try::from_output", from_output);
        }

        if let Some(expr) = ast::Expr::cast(node.clone()) {
            // Each adjustment includes its own source type: a chain can invoke
            // several different Deref implementations before reaching a field.
            for adjustment in self.sema.expr_adjustments(&expr).unwrap_or_default() {
                let hir::Adjust::Deref(Some(hir::OverloadedDeref(mutability))) = adjustment.kind
                else {
                    continue;
                };
                let (lang_item, name) = match mutability {
                    hir::Mutability::Shared => (hir::LangItem::Deref_deref, "Deref::deref"),
                    hir::Mutability::Mut => {
                        (hir::LangItem::DerefMut_deref_mut, "DerefMut::deref_mut")
                    }
                };
                let method = resolve_lang_method(
                    &self.sema,
                    self.root_crate,
                    adjustment.source,
                    &[],
                    lang_item,
                );
                self.emit_dispatch(owner, node, name, method);
            }
        }
    }

    fn emit_dispatch(
        &mut self,
        owner: &str,
        node: &SyntaxNode,
        name: &str,
        method: DispatchResult,
    ) {
        let (target, resolution, reason) = match method {
            Ok(method) => (
                Some(self.definition(method.into())),
                "semantic",
                format!("implicit {name}"),
            ),
            Err(error) => (None, "unresolved", format!("implicit {name}: {error}")),
        };
        self.emit(owner, target, "operator", node, resolution, Some(&reason));
    }
}

fn expression_type<'db>(
    sema: &Semantics<'db, RootDatabase>,
    expr: Option<ast::Expr>,
) -> Result<hir::Type<'db>, &'static str> {
    sema.type_of_expr(&expr.ok_or("operand expression unavailable")?)
        .map(|info| info.adjusted())
        .ok_or("operand type unavailable")
}

fn resolve_lang_method<'db>(
    sema: &Semantics<'db, RootDatabase>,
    krate: hir::Crate,
    self_ty: hir::Type<'db>,
    args: &[hir::Type<'db>],
    lang_item: hir::LangItem,
) -> DispatchResult {
    if self_ty.contains_unknown() || args.iter().any(hir::Type::contains_unknown) {
        return Err("dispatch type contains unknown components");
    }
    let method =
        hir::Function::lang(sema.db, krate, lang_item).ok_or("language method unavailable")?;
    let trait_ = method
        .as_assoc_item(sema.db)
        .and_then(|item| item.container_trait(sema.db))
        .ok_or("language method's trait unavailable")?;
    if !self_ty.impls_trait(sema.db, trait_, args) {
        return Err("required trait implementation unavailable");
    }
    // These language traits have only type parameters, including Self; none of
    // the dispatched methods adds another generic parameter. This matches the
    // public HIR resolver's substitution contract. A generic/dynamic bound can
    // legitimately resolve to the trait declaration rather than an impl body.
    sema.resolve_trait_impl_method(
        self_ty.clone(),
        trait_,
        method,
        std::iter::once(self_ty).chain(args.iter().cloned()),
    )
    .ok_or("trait method resolution unavailable")
}

fn try_associated_type<'db>(
    sema: &Semantics<'db, RootDatabase>,
    krate: hir::Crate,
    ty: &hir::Type<'db>,
    name: &str,
) -> Result<hir::Type<'db>, &'static str> {
    let trait_ =
        hir::Trait::lang(sema.db, krate, hir::LangItem::Try).ok_or("Try trait unavailable")?;
    if ty.contains_unknown() || !ty.impls_trait(sema.db, trait_, &[]) {
        return Err("Try operand type unavailable");
    }
    let alias = trait_
        .items(sema.db)
        .into_iter()
        .find_map(|item| match item {
            hir::AssocItem::TypeAlias(alias) if alias.name(sema.db).as_str() == name => Some(alias),
            _ => None,
        })
        .ok_or("Try associated type declaration unavailable")?;
    ty.normalize_trait_assoc_type(sema.db, &[], alias)
        .ok_or("Try associated type unavailable")
}

/// Find the actual question-mark exit boundary, including macro expansions.
/// Async functions/blocks/closures exit with Future::Output, not their Future.
fn try_target<'db>(
    sema: &Semantics<'db, RootDatabase>,
    expr: &ast::TryExpr,
) -> Result<(hir::Type<'db>, bool), &'static str> {
    for parent in sema.ancestors_with_macros(expr.syntax().clone()) {
        if let Some(block) = ast::BlockExpr::cast(parent.clone()) {
            if let Some(modifier) = block.try_block_modifier() {
                let ty = expression_type(sema, Some(block.into()))?;
                return Ok((ty, modifier.ty().is_none()));
            }
            if block.async_token().is_some() {
                let ty = expression_type(sema, Some(block.into()))?
                    .future_output(sema.db)
                    .ok_or("async block output type unavailable")?;
                return Ok((ty, false));
            }
            if block.const_token().is_some() || block.gen_token().is_some() {
                return Err("question-mark exit boundary unsupported");
            }
        }
        if let Some(closure) = ast::ClosureExpr::cast(parent.clone()) {
            let is_async = closure.async_token().is_some();
            let mut ty = expression_type(sema, Some(closure.into()))?
                .as_callable(sema.db)
                .ok_or("closure signature unavailable")?
                .return_type();
            if is_async {
                ty = ty
                    .future_output(sema.db)
                    .ok_or("async closure output type unavailable")?;
            }
            return Ok((ty, false));
        }
        if let Some(function) = ast::Fn::cast(parent) {
            let function = sema
                .to_def(&function)
                .ok_or("enclosing function unavailable")?;
            let ty = if function.is_async(sema.db) {
                function
                    .async_ret_type(sema.db)
                    .ok_or("async function output type unavailable")?
            } else {
                function.ret_type(sema.db)
            };
            return Ok((ty, false));
        }
    }
    Err("question-mark exit boundary unavailable")
}
