mod load;

use anyhow::{Context, Result};
use ra_ap_hir::{self as hir, Semantics};
use ra_ap_syntax::{AstNode, ast};

fn main() -> Result<()> {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixture");
    let mut workspace = load::load(&fixture, &Default::default())?;
    anyhow::ensure!(workspace.notes.is_empty(), "loader gaps: {:?}", workspace.notes);
    let target = workspace.targets().iter().find(|target| target.kind == "lib").cloned().context("fixture lib target")?;
    let krate = workspace.select_target(&target)?;
    let db = &workspace.db;
    hir::attach_db(db, || -> Result<()> {
        let sema = Semantics::new(db);
        let edition = krate.edition(db);
        let mut leaf_clone = None;
        let mut holder_clone = None;
        for module in krate.modules(db) {
            for implementation in module.impl_defs(db) {
                let Some(adt) = implementation.self_ty(db).as_adt() else {continue};
                let name = adt.name(db).display(db, edition).to_string();
                for item in implementation.items(db) {
                    let hir::AssocItem::Function(method) = item else {continue};
                    if method.name(db).display(db, edition).to_string() == "clone" {
                        if name == "Leaf" {leaf_clone = Some(method);}
                        if name == "Holder" {holder_clone = Some(method);}
                    }
                }
            }
        }
        let leaf_clone = leaf_clone.context("handwritten Leaf::clone")?;
        let holder_clone = holder_clone.context("derived Holder::clone")?;
        let source = sema.source_with_range(holder_clone).context("derived method source range")?;
        let function = source.value.1.context("derived method must expose a real AST body")?;
        let body = function.body().context("derived method body")?;
        let call = body.syntax().descendants().filter_map(ast::MethodCallExpr::cast).find(|call| {
            call.name_ref().is_some_and(|name| name.text() == "clone")
        }).context("generated field clone call")?;
        let resolved = sema.resolve_method_call(&call).context("generated field clone call must resolve")?;
        anyhow::ensure!(resolved == leaf_clone, "derived call resolved to {:?}, expected {:?}", resolved, leaf_clone);
        let resolved_source = sema.source(resolved).context("resolved Leaf::clone source")?;

        let core = hir::Crate::all(db).into_iter().find(|krate| krate.display_name(db).is_some_and(|name| name.canonical_name().as_str() == "core")).context("core crate")?;
        let mut external_synthetic = 0;
        for module in core.modules(db) {
            if !module.name(db).is_some_and(|name| name.display(db, edition).to_string() == "cmp") {continue}
            for implementation in module.impl_defs(db) {
                if !implementation.self_ty(db).as_adt().is_some_and(|adt| adt.name(db).display(db, edition).to_string() == "Ordering") {continue}
                for item in implementation.items(db) {
                    let hir::AssocItem::Function(method) = item else {continue};
                    if sema.source_with_range(method).is_some_and(|source| source.value.1.is_none()) {external_synthetic += 1;}
                }
            }
        }
        anyhow::ensure!(external_synthetic > 0, "sysroot derives should retain the synthetic fast path");
        println!("{}",serde_json::to_string_pretty(&serde_json::json!({
            "backend":"rust-analyzer 0.0.352 with local-derive scratch patch",
            "derived_body":function.syntax().text().to_string(),
            "generated_call":call.syntax().text().to_string(),
            "resolved_to_handwritten_leaf_clone":resolved == leaf_clone,
            "resolved_target_body":resolved_source.value.syntax().text().to_string(),
            "derived_call_source_precision":if sema.original_range_opt(call.syntax()).is_some(){"exact"}else{"macro_callsite"},
            "sysroot_ordering_synthetic_methods":external_synthetic,
            "target":target.id,
        }))?);
        Ok(())
    })
}
