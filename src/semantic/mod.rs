//! Cargo semantic extraction through one pinned rust-analyzer boundary.
mod dispatch;
mod formatting;
pub mod load;
mod macros;

use crate::{
    extract::Analysis,
    model::{ActualUse, Snapshot, Source},
};
use either::Either;
use ra_ap_hir::{self as hir, AsAssocItem, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use ra_ap_vfs::{FileId, Vfs};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

pub use load::Options;

pub fn analyze(input: &Path, options: &Options) -> anyhow::Result<Analysis> {
    let mut workspace = load::load(input, options)?;
    workspace.configuration.push(
        "Backend patch local-derived-bodies: full builtin derive expansions for workspace and path crates"
            .to_owned(),
    );
    let targets = workspace.targets().to_vec();
    let mut snapshot = Snapshot::default();
    snapshot.insert("workspace", None, "workspace", "workspace", None);
    let mut definition_origins = HashMap::new();
    let mut target_records = Vec::new();
    for target in &targets {
        eprintln!("Analyzing {} ({})", target.name, target.kind);
        let started = std::time::Instant::now();
        let first_use = snapshot.uses.len();
        let first_note = snapshot.limitations.len();
        let krate = match workspace.select_target(target) {
            Ok(krate) => krate,
            Err(error) => {
                snapshot
                    .limitations
                    .push(format!("{}: target loading failed: {error:#}", target.id));
                continue;
            }
        };
        let mut collector = Collector {
            db: &workspace.db,
            sema: Semantics::new(&workspace.db),
            vfs: &workspace.vfs,
            source_root: &workspace.source_root,
            root_crate: krate,
            targets: &targets,
            snapshot: &mut snapshot,
            definition_origins: &mut definition_origins,
            definitions: HashMap::new(),
            modules: HashMap::new(),
            fields: HashMap::new(),
            impls: HashMap::new(),
            queue: VecDeque::new(),
            scheduled: HashSet::new(),
            visited: HashSet::new(),
            inactive: Vec::new(),
            files: HashMap::new(),
            file_keys: HashMap::new(),
        };
        hir::attach_db(&workspace.db, || collector.collect());
        let uses = &snapshot.uses[first_use..];
        let unresolved = uses.iter().filter(|usage| usage.to.is_none()).count();
        eprintln!(
            "Analyzed {}: {} observations, {} unresolved, {} coverage notes ({:.1}s)",
            target.name,
            uses.len(),
            unresolved,
            snapshot.limitations.len() - first_note,
            started.elapsed().as_secs_f64()
        );
        target_records.push(serde_json::json!({
            "id": target.id, "package": target.package, "name": target.name,
            "kind": target.kind, "features": target.active_features, "cfg": target.effective_cfgs,
            "observations": uses.len(), "unresolved_observations": unresolved,
        }));
    }
    snapshot.limitations.extend(workspace.notes);
    snapshot.limitations.sort();
    snapshot.limitations.dedup();
    snapshot.uses.sort_by(|a, b| {
        (
            &a.from,
            &a.source.file,
            a.source.line,
            &a.kind,
            &a.spelling,
            &a.to,
        )
            .cmp(&(
                &b.from,
                &b.source.file,
                b.source.line,
                &b.kind,
                &b.spelling,
                &b.to,
            ))
    });
    let unresolved = snapshot
        .uses
        .iter()
        .filter(|usage| usage.to.is_none())
        .count();
    snapshot.analysis = Some(serde_json::json!({
        "backend": "rust-analyzer", "version": "0.0.352",
        "patches": ["local-derived-bodies"],
        "complete": unresolved == 0 && snapshot.limitations.is_empty(),
        "unresolved_observations": unresolved,
        "configuration": workspace.configuration,
        "targets": target_records,
        "tests": false,
    }));
    Ok(Analysis {
        snapshot,
        source_root: workspace.source_root,
    })
}

struct Collector<'a> {
    db: &'a RootDatabase,
    sema: Semantics<'a, RootDatabase>,
    vfs: &'a Vfs,
    source_root: &'a Path,
    root_crate: hir::Crate,
    targets: &'a [load::Target],
    snapshot: &'a mut Snapshot,
    definition_origins: &'a mut HashMap<String, (&'static str, Option<String>)>,
    definitions: HashMap<hir::ModuleDef, String>,
    modules: HashMap<hir::Module, String>,
    fields: HashMap<hir::Field, String>,
    impls: HashMap<hir::Impl, String>,
    queue: VecDeque<hir::ModuleDef>,
    scheduled: HashSet<hir::ModuleDef>,
    visited: HashSet<(hir::HirFileId, TextRange, ra_ap_syntax::SyntaxKind)>,
    inactive: Vec<(hir::HirFileId, TextRange)>,
    files: HashMap<FileId, String>,
    file_keys: HashMap<hir::HirFileId, String>,
}

impl Collector<'_> {
    fn collect(&mut self) {
        for module in self.root_crate.modules(self.db) {
            self.module(module);
            if let Some(file) = module.as_source_file_id(self.db) {
                if let Some(errors) = file.parse_errors(self.db) {
                    for error in errors {
                        self.snapshot.limitations.push(format!(
                            "{}: syntax error {error:?}",
                            self.vfs.file_path(file.file_id(self.db))
                        ));
                    }
                }
            }
            let mut diagnostics = Vec::new();
            module.diagnostics(self.db, &mut diagnostics, false);
            for diagnostic in diagnostics {
                if let hir::AnyDiagnostic::InactiveCode(code) = diagnostic {
                    self.inactive
                        .push((code.node.file_id, code.node.value.text_range()));
                } else {
                    let message = format!("{diagnostic:?}");
                    if ![
                        "IncorrectCase",
                        "RemoveTrailingReturn",
                        "RemoveUnnecessaryElse",
                        "UnusedMustUse",
                        "ReplaceFilterMapNextWithFindMap",
                        "ElidedLifetimesInPath",
                        "UnreachableLabel",
                    ]
                    .iter()
                    .any(|name| message.starts_with(name))
                    {
                        self.snapshot.limitations.push(format!(
                            "{}: {}",
                            self.crate_name(self.root_crate),
                            message.chars().take(800).collect::<String>()
                        ));
                    }
                }
            }
            for definition in module.declarations(self.db) {
                self.definition(definition);
            }
            for implementation in module.impl_defs(self.db) {
                self.implementation(implementation);
            }
        }
        // Visit complete module syntax as well as semantic declarations: item-level
        // macros, unnamed constants, and nested items can otherwise disappear.
        for module in self.root_crate.modules(self.db) {
            let owner = self.module(module);
            let node = self.sema.module_definition_node(module).value;
            self.walk(node, &owner, 0);
        }
        while let Some(definition) = self.queue.pop_front() {
            if matches!(
                definition,
                hir::ModuleDef::Module(_)
                    | hir::ModuleDef::Macro(_)
                    | hir::ModuleDef::BuiltinType(_)
            ) {
                continue;
            }
            let owner = self.definition(definition);
            if let Some(node) = self.definition_source(definition) {
                self.walk(node, &owner, 0);
            } else if let hir::ModuleDef::Function(function) = definition {
                if function.as_assoc_item(self.db).is_some() {
                    // Builtin derives may have a semantic method but no emitted AST.
                    self.snapshot.limitations.push(format!("Generated method {owner} has no source body exposed by the semantic analyzer."));
                }
            }
        }
    }

    fn crate_name(&self, krate: hir::Crate) -> String {
        krate
            .display_name(self.db)
            .map(|name| name.to_string())
            .unwrap_or_else(|| "crate".into())
    }

    fn crate_id(&mut self, krate: hir::Crate) -> String {
        let name = self.crate_name(krate);
        let file = krate.root_file(self.db);
        if let Some(target) = self
            .targets
            .iter()
            .find(|target| target.root_file == file && target.name.replace('-', "_") == name)
        {
            let package = format!("package:{}", target.package);
            self.snapshot.insert(
                &package,
                Some("workspace"),
                &target.package,
                "package",
                None,
            );
            self.snapshot
                .insert(&target.id, Some(&package), &target.name, "crate", None);
            return target.id.clone();
        }
        self.snapshot.insert(
            "external",
            Some("workspace"),
            "External dependencies",
            "package",
            None,
        );
        let identity = format!(
            "{}:{}:{:?}",
            name,
            krate.version(self.db).unwrap_or_default(),
            self.vfs.file_path(file)
        );
        let id = format!("external:{}:{}", name, short_hash(&identity));
        self.snapshot
            .insert(&id, Some("external"), &name, "crate", None);
        id
    }

    fn module(&mut self, module: hir::Module) -> String {
        if let Some(id) = self.modules.get(&module) {
            return id.clone();
        }
        let id = if let Some(parent) = module.parent(self.db) {
            let parent = self.module(parent);
            let name = module
                .name(self.db)
                .map(|name| {
                    name.display(self.db, module.krate(self.db).edition(self.db))
                        .to_string()
                })
                .unwrap_or_else(|| "<block>".into());
            let node = self.sema.module_definition_node(module);
            let source = self.source(&node.value).map(|(source, _)| source);
            let id = if name == "<block>" {
                format!("{parent}::{name}@{}", self.node_key(&node.value))
            } else {
                format!("{parent}::{name}")
            };
            self.snapshot
                .insert(&id, Some(&parent), &name, "module", source);
            id
        } else {
            self.crate_id(module.krate(self.db))
        };
        self.modules.insert(module, id.clone());
        id
    }

    fn definition(&mut self, definition: hir::ModuleDef) -> String {
        if let Some(id) = self.definitions.get(&definition) {
            return id.clone();
        }
        if let hir::ModuleDef::Module(module) = definition {
            return self.module(module);
        }
        let edition = definition
            .module(self.db)
            .map(|module| module.krate(self.db).edition(self.db))
            .unwrap_or(ra_ap_span::Edition::CURRENT);
        let name = definition
            .name(self.db)
            .map(|name| name.display(self.db, edition).to_string())
            .unwrap_or_else(|| "<anonymous const>".into());
        let assoc = match definition {
            hir::ModuleDef::Function(value) => value.as_assoc_item(self.db),
            hir::ModuleDef::Const(value) => value.as_assoc_item(self.db),
            hir::ModuleDef::TypeAlias(value) => value.as_assoc_item(self.db),
            _ => None,
        };
        let (parent, disambiguator) = if let Some(assoc) = assoc {
            match assoc.container(self.db) {
                hir::AssocItemContainer::Trait(value) => {
                    (self.definition(value.into()), String::new())
                }
                hir::AssocItemContainer::Impl(value) => {
                    let parent = self.implementation_owner(value);
                    let key = self.impl_key(value);
                    (parent, format!("::<impl@{key}>"))
                }
            }
        } else if let hir::ModuleDef::EnumVariant(value) = definition {
            (
                self.definition(value.parent_enum(self.db).into()),
                String::new(),
            )
        } else if let Some(module) = definition.module(self.db) {
            (self.module(module), String::new())
        } else {
            self.snapshot
                .insert("builtin", Some("workspace"), "Rust builtins", "crate", None);
            ("builtin".into(), String::new())
        };
        let kind = match definition {
            hir::ModuleDef::Function(_) => {
                if assoc.is_some() {
                    "method"
                } else {
                    "function"
                }
            }
            hir::ModuleDef::Adt(hir::Adt::Struct(_)) => "struct",
            hir::ModuleDef::Adt(hir::Adt::Enum(_)) => "enum",
            hir::ModuleDef::Adt(hir::Adt::Union(_)) => "union",
            hir::ModuleDef::EnumVariant(_) => "variant",
            hir::ModuleDef::Const(_) => "constant",
            hir::ModuleDef::Static(_) => "static",
            hir::ModuleDef::Trait(_) => "trait",
            hir::ModuleDef::TypeAlias(_) => "type_alias",
            hir::ModuleDef::BuiltinType(_) => "builtin_type",
            hir::ModuleDef::Macro(_) => "macro",
            hir::ModuleDef::Module(_) => unreachable!(),
        };
        let node = self.definition_source(definition);
        let source = node
            .as_ref()
            .and_then(|node| self.source(node))
            .map(|(source, _)| source);
        // Coalesce the same source definition across target contexts, but never
        // use its display line as identity: anonymous items and macro-generated
        // declarations can share a line while having distinct syntax origins.
        let origin = (kind, node.as_ref().map(|node| self.node_key(node)));
        let mut id = format!("{parent}{disambiguator}::{name}");
        if self
            .definition_origins
            .get(&id)
            .is_some_and(|existing| existing != &origin)
            || self
                .snapshot
                .elements
                .get(&id)
                .is_some_and(|existing| existing.kind != kind)
        {
            id = format!(
                "{parent}{disambiguator}::<{kind}@{}>::{name}",
                origin
                    .1
                    .as_ref()
                    .cloned()
                    .unwrap_or_else(|| short_hash(&format!("{definition:?}")))
            );
        }
        self.definition_origins.insert(id.clone(), origin);
        self.snapshot
            .insert(&id, Some(&parent), &name, kind, source);
        self.definitions.insert(definition, id.clone());
        if definition
            .module(self.db)
            .is_some_and(|module| module.krate(self.db) == self.root_crate)
            && self.scheduled.insert(definition)
        {
            self.queue.push_back(definition);
        }
        match definition {
            hir::ModuleDef::Adt(hir::Adt::Struct(value)) => {
                for field in value.fields(self.db) {
                    self.field(field);
                }
            }
            hir::ModuleDef::Adt(hir::Adt::Union(value)) => {
                for field in value.fields(self.db) {
                    self.field(field);
                }
            }
            hir::ModuleDef::Adt(hir::Adt::Enum(value)) => {
                for variant in value.variants(self.db) {
                    self.definition(variant.into());
                }
            }
            hir::ModuleDef::EnumVariant(value) => {
                for field in value.fields(self.db) {
                    self.field(field);
                }
            }
            hir::ModuleDef::Trait(value) => {
                for member in value.items(self.db) {
                    self.definition(member.into());
                }
            }
            _ => {}
        }
        id
    }

    fn field(&mut self, field: hir::Field) -> String {
        if let Some(id) = self.fields.get(&field) {
            return id.clone();
        }
        let parent = self.definition(field.parent_def(self.db).into());
        let name = field
            .name(self.db)
            .display(self.db, self.root_crate.edition(self.db))
            .to_string();
        let id = format!("{parent}::<field>::{name}");
        let source = self
            .sema
            .source(field)
            .and_then(|node| self.source(node.value.syntax()))
            .map(|(source, _)| source);
        self.snapshot
            .insert(&id, Some(&parent), &name, "field", source);
        self.fields.insert(field, id.clone());
        id
    }

    fn implementation_owner(&mut self, implementation: hir::Impl) -> String {
        if let Some(adt) = implementation.self_ty(self.db).as_adt() {
            return self.definition(adt.into());
        }
        let parent = self.module(implementation.module(self.db));
        let id = format!("{parent}::<impl@{}>", self.impl_key(implementation));
        let name = implementation
            .trait_(self.db)
            .map(|value| {
                format!(
                    "impl {}",
                    value
                        .name(self.db)
                        .display(self.db, self.root_crate.edition(self.db))
                )
            })
            .unwrap_or_else(|| "impl".into());
        let source = self
            .sema
            .source(implementation)
            .and_then(|node| self.source(node.value.syntax()))
            .map(|(source, _)| source);
        self.snapshot
            .insert(&id, Some(&parent), &name, "impl", source);
        id
    }

    fn impl_key(&mut self, implementation: hir::Impl) -> String {
        if let Some(node) = self.sema.source(implementation) {
            return self.node_key(node.value.syntax());
        }
        short_hash(&format!(
            "{:?}:{:?}",
            implementation.self_ty(self.db).as_adt(),
            implementation.trait_(self.db)
        ))
    }

    fn implementation(&mut self, implementation: hir::Impl) -> String {
        if let Some(id) = self.impls.get(&implementation) {
            return id.clone();
        }
        let owner = self.implementation_owner(implementation);
        self.impls.insert(implementation, owner.clone());
        if let Some(node) = self.sema.source(implementation) {
            if let Some(trait_) = implementation.trait_(self.db) {
                let target = self.definition(trait_.into());
                self.emit(
                    &owner,
                    Some(target),
                    "implements",
                    node.value.syntax(),
                    "semantic",
                    None,
                );
            }
            self.walk(node.value.syntax().clone(), &owner, 0);
        }
        for item in implementation.items(self.db) {
            self.definition(item.into());
        }
        owner
    }

    fn definition_source(&self, definition: hir::ModuleDef) -> Option<SyntaxNode> {
        macro_rules! source {
            ($value:expr) => {
                self.sema
                    .source($value)
                    .map(|source| source.value.syntax().clone())
            };
        }
        match definition {
            hir::ModuleDef::Function(value) => self
                .sema
                .source_with_range(value)
                .and_then(|source| source.value.1.map(|node| node.syntax().clone())),
            hir::ModuleDef::Adt(hir::Adt::Struct(value)) => source!(value),
            hir::ModuleDef::Adt(hir::Adt::Enum(value)) => source!(value),
            hir::ModuleDef::Adt(hir::Adt::Union(value)) => source!(value),
            hir::ModuleDef::EnumVariant(value) => source!(value),
            hir::ModuleDef::Const(value) => source!(value),
            hir::ModuleDef::Static(value) => source!(value),
            hir::ModuleDef::Trait(value) => source!(value),
            hir::ModuleDef::TypeAlias(value) => source!(value),
            hir::ModuleDef::Macro(value) => source!(value),
            hir::ModuleDef::Module(value) => Some(self.sema.module_definition_node(value).value),
            hir::ModuleDef::BuiltinType(_) => None,
        }
    }

    fn file_key(&mut self, file: hir::HirFileId) -> String {
        if let Some(key) = self.file_keys.get(&file) {
            return key.clone();
        }
        let key = match file {
            hir::HirFileId::FileId(file) => format!(
                "{:?}:{:?}",
                self.vfs.file_path(file.file_id(self.db)),
                file.edition(self.db)
            ),
            hir::HirFileId::MacroFile(call) => {
                // Source callsites alone cannot distinguish separate derives or
                // nested expansions. Keep their complete expansion origin, using
                // file-local AST IDs rather than database-local Salsa identities.
                let location = call.loc(self.db);
                let definition = location.def.kind.erased_ast_id();
                let detail = match &location.kind {
                    ra_ap_hir_expand::MacroCallKind::FnLike {
                        expand_to, eager, ..
                    } => {
                        format!("call:{expand_to:?}:eager={}", eager.is_some())
                    }
                    ra_ap_hir_expand::MacroCallKind::Derive {
                        derive_attr_index,
                        derive_index,
                        ..
                    } => format!("derive:{derive_attr_index:?}:{derive_index}"),
                    ra_ap_hir_expand::MacroCallKind::Attr {
                        censored_attr_ids, ..
                    } => {
                        format!("attribute:{:?}", censored_attr_ids.invoc_attr())
                    }
                };
                let invocation = location.kind.erased_ast_id();
                let parent = self.file_key(location.kind.file_id());
                let definition_file = self.file_key(definition.file_id);
                short_hash(&format!(
                    "{parent}:{invocation:?}:{detail}:{definition_file}:{:?}",
                    definition.value
                ))
            }
        };
        self.file_keys.insert(file, key.clone());
        key
    }

    fn node_key(&mut self, node: &SyntaxNode) -> String {
        let range = self.sema.original_range(node);
        let mut identity = format!(
            "{:?}:{}:{}:{:?}",
            self.vfs.file_path(range.file_id.file_id(self.db)),
            u32::from(range.range.start()),
            u32::from(node.text_range().start()),
            node.kind()
        );
        let file = self.sema.hir_file_for(node);
        if file.is_macro() {
            identity.push(':');
            identity.push_str(&self.file_key(file));
        }
        short_hash(&identity)
    }

    fn source(&mut self, node: &SyntaxNode) -> Option<(Source, bool)> {
        let exact = self.sema.original_range_opt(node);
        let range = exact.unwrap_or_else(|| self.sema.original_range(node));
        let path = self
            .vfs
            .file_path(range.file_id.file_id(self.db))
            .as_path()?;
        let path: &Path = path.as_ref();
        let text = self
            .files
            .entry(range.file_id.file_id(self.db))
            .or_insert_with(|| fs::read_to_string(path).unwrap_or_default());
        let offset = usize::from(range.range.start()).min(text.len());
        let line = text.as_bytes()[..offset]
            .iter()
            .filter(|&&byte| byte == b'\n')
            .count()
            + 1;
        Some((
            Source {
                file: path
                    .strip_prefix(self.source_root)
                    .unwrap_or(path)
                    .display()
                    .to_string(),
                line,
            },
            exact.is_some(),
        ))
    }

    fn aggregate(&self, id: &str) -> (String, Option<String>) {
        let Some(element) = self.snapshot.elements.get(id) else {
            return (id.into(), None);
        };
        if matches!(element.kind.as_str(), "method" | "field" | "variant") {
            if let Some(parent) = &element.parent {
                return (parent.clone(), Some(id.into()));
            }
        }
        (id.into(), None)
    }

    fn emit(
        &mut self,
        owner: &str,
        target: Option<String>,
        kind: &str,
        node: &SyntaxNode,
        resolution: &str,
        reason: Option<&str>,
    ) {
        let Some((source, exact)) = self.source(node) else {
            self.snapshot
                .limitations
                .push(format!("{owner}: {kind} has no physical source mapping"));
            return;
        };
        let (from, member) = self.aggregate(owner);
        let (to, target_member) = match target {
            Some(id) => {
                let (to, member) = self.aggregate(&id);
                (Some(to), member)
            }
            None => (None, None),
        };
        self.snapshot.uses.push(ActualUse {
            from,
            to,
            kind: kind.into(),
            spelling: node.text().to_string().chars().take(160).collect(),
            member,
            target_member,
            source,
            resolution: resolution.into(),
            reason: reason.map(str::to_owned),
            source_precision: Some(if exact { "exact" } else { "macro_callsite" }.into()),
        });
    }

    fn walk(&mut self, node: SyntaxNode, owner: &str, depth: usize) {
        if depth > 128 {
            self.snapshot
                .limitations
                .push(format!("{owner}: macro expansion depth exceeds 128"));
            return;
        }
        let file = self.sema.hir_file_for(&node);
        let range = node.text_range();
        if self.inactive.iter().any(|(inactive_file, inactive_range)| {
            *inactive_file == file && inactive_range.contains_range(range)
        }) {
            return;
        }
        if !self.visited.insert((file, range, node.kind())) {
            return;
        }
        if ast::Use::can_cast(node.kind())
            || ast::ExternCrate::can_cast(node.kind())
            || ast::MacroRules::can_cast(node.kind())
            || ast::MacroDef::can_cast(node.kind())
            || ast::AssocItemList::can_cast(node.kind())
        {
            return;
        }
        let mut owner = owner.to_string();
        if let Some(item) = ast::Item::cast(node.clone()) {
            if let Some(expanded) = self.sema.expand_attr_macro(&item) {
                let target = self
                    .sema
                    .resolve_attr_macro_call(&item)
                    .map(|value| self.definition(value.into()));
                self.emit(&owner, target, "macro", &node, "semantic", None);
                if let Some(error) = expanded.err {
                    self.snapshot
                        .limitations
                        .push(format!("{owner}: attribute expansion: {error:?}"));
                }
                self.walk(expanded.value.value, &owner, depth + 1);
                return;
            }
        }
        if let Some(module) =
            ast::Module::cast(node.clone()).and_then(|value| self.sema.to_def(&value))
        {
            owner = self.module(module);
        }
        macro_rules! owned {
            ($ast:ty) => {
                if let Some(ast) = <$ast>::cast(node.clone()) {
                    if let Some(definition) = self.sema.to_def(&ast) {
                        let definition: hir::ModuleDef = definition.into();
                        if definition
                            .module(self.db)
                            .is_some_and(|module| module.krate(self.db) != self.root_crate)
                        {
                            self.snapshot.limitations.push(format!(
                                "{owner}: shared source resolves in another crate context"
                            ));
                            return;
                        }
                        owner = self.definition(definition);
                    } else {
                        let is_test = node
                            .children()
                            .filter_map(ast::Attr::cast)
                            .any(|attr| attr.simple_name().as_deref() == Some("test"));
                        if !is_test {
                            let source = self
                                .source(&node)
                                .map(|(source, _)| format!("{}:{}", source.file, source.line))
                                .unwrap_or_else(|| owner.clone());
                            self.snapshot.limitations.push(format!(
                                "{source}: source declaration has no semantic definition ({:?})",
                                node.kind()
                            ));
                        }
                        return;
                    }
                }
            };
        }
        owned!(ast::Fn);
        owned!(ast::Const);
        owned!(ast::Static);
        owned!(ast::Struct);
        owned!(ast::Enum);
        owned!(ast::Union);
        owned!(ast::Trait);
        owned!(ast::TypeAlias);
        owned!(ast::Variant);
        if let Some(implementation) =
            ast::Impl::cast(node.clone()).and_then(|value| self.sema.to_def(&value))
        {
            owner = self.implementation(implementation);
        }
        if let Some(field) =
            ast::RecordField::cast(node.clone()).and_then(|field| self.sema.to_def(&field))
        {
            owner = self.field(field);
        }
        if let Some(field) =
            ast::TupleField::cast(node.clone()).and_then(|field| self.sema.to_def(&field))
        {
            owner = self.field(field);
        }
        if let Some(attr) = ast::Attr::cast(node.clone()) {
            if let Some(meta) = attr.meta() {
                if let Some(macros) = self.sema.resolve_derive_macro(&meta) {
                    for macro_ in macros.into_iter().flatten() {
                        let target = self.definition(macro_.into());
                        self.emit(&owner, Some(target), "macro", &node, "semantic", None);
                    }
                }
                if let Some(expansions) = self.sema.expand_derive_macro(&meta) {
                    for expansion in expansions.into_iter().flatten() {
                        if let Some(error) = expansion.err {
                            self.snapshot
                                .limitations
                                .push(format!("{owner}: derive expansion: {error:?}"));
                        }
                        self.walk(expansion.value, &owner, depth + 1);
                    }
                }
            }
            return;
        }
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            if let Some(reason) = self.unsupported_lexical_macro(&call) {
                self.emit(&owner, None, "macro", &node, "unresolved", Some(&reason));
                return;
            }
            let target = self
                .sema
                .resolve_macro_call(&call)
                .map(|target| self.definition(target.into()));
            let resolution = if target.is_some() {
                "semantic"
            } else {
                "unresolved"
            };
            self.emit(
                &owner,
                target,
                "macro",
                &node,
                resolution,
                (resolution == "unresolved").then_some("macro definition unavailable"),
            );
            if let Some(id) = self.sema.to_def(&call) {
                let expanded = self.sema.expand(id);
                if let Some(error) = expanded.err {
                    self.snapshot
                        .limitations
                        .push(format!("{owner}: macro expansion: {error:?}"));
                }
                self.walk(expanded.value, &owner, depth + 1);
            } else {
                self.snapshot
                    .limitations
                    .push(format!("{owner}: macro invocation could not be expanded"));
            }
            return;
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let target = self
                .sema
                .resolve_method_call(&call)
                .map(|value| self.definition(value.into()));
            let resolution = if target.is_some() {
                "semantic"
            } else {
                "unresolved"
            };
            self.emit(
                &owner,
                target,
                "method_call",
                &node,
                resolution,
                (resolution == "unresolved").then_some("receiver method inference failed"),
            );
        } else if let Some(field) = ast::FieldExpr::cast(node.clone()) {
            let (target, resolution) = match self.sema.resolve_field(&field) {
                Some(Either::Left(value)) => (Some(self.field(value)), "semantic"),
                Some(Either::Right(_)) => (Some(owner.clone()), "tuple_field"),
                None => (None, "unresolved"),
            };
            self.emit(
                &owner,
                target,
                "field_access",
                &node,
                resolution,
                (resolution == "unresolved").then_some("receiver field inference failed"),
            );
        } else if let Some(path) = ast::Path::cast(node.clone()) {
            if !node
                .parent()
                .is_some_and(|parent| ast::Path::can_cast(parent.kind()))
            {
                let kind = path_kind(&node);
                let (target, resolution) = match self.sema.resolve_path(&path) {
                    Some(hir::PathResolution::Def(definition)) => {
                        (Some(self.definition(definition)), "semantic")
                    }
                    Some(hir::PathResolution::Local(_)) => (Some(owner.clone()), "local_binding"),
                    Some(hir::PathResolution::TypeParam(_))
                    | Some(hir::PathResolution::ConstParam(_)) => {
                        (Some(owner.clone()), "generic_parameter")
                    }
                    Some(hir::PathResolution::SelfType(value)) => {
                        (Some(self.implementation_owner(value)), "semantic")
                    }
                    Some(_) => (Some(owner.clone()), "language_attribute"),
                    None => (None, "unresolved"),
                };
                self.emit(
                    &owner,
                    target,
                    kind,
                    &node,
                    resolution,
                    (resolution == "unresolved").then_some("path resolution failed"),
                );
            }
        } else if let Some(call) = ast::CallExpr::cast(node.clone()) {
            if let Some(callee) = call.expr() {
                if !matches!(callee, ast::Expr::PathExpr(_)) {
                    let target =
                        self.sema
                            .resolve_expr_as_callable(&callee)
                            .map(|callable| match callable.kind() {
                                hir::CallableKind::Function(value) => self.definition(value.into()),
                                hir::CallableKind::TupleStruct(value) => {
                                    self.definition(value.into())
                                }
                                hir::CallableKind::TupleEnumVariant(value) => {
                                    self.definition(value.into())
                                }
                                _ => owner.clone(),
                            });
                    let resolution = if target.is_some() {
                        "semantic_callable"
                    } else {
                        "unresolved"
                    };
                    self.emit(
                        &owner,
                        target,
                        "call",
                        &node,
                        resolution,
                        (resolution == "unresolved").then_some("callable type unavailable"),
                    );
                }
            }
        }
        if let Some(field) = ast::RecordExprField::cast(node.clone()) {
            let target = self
                .sema
                .resolve_record_field(&field)
                .map(|(value, _, _)| self.field(value));
            let resolution = if target.is_some() {
                "semantic"
            } else {
                "unresolved"
            };
            self.emit(
                &owner,
                target,
                "field_access",
                &node,
                resolution,
                (resolution == "unresolved").then_some("constructed field inference failed"),
            );
        }
        if let Some(field) = ast::RecordPatField::cast(node.clone()) {
            let target = self
                .sema
                .resolve_record_pat_field(&field)
                .map(|(value, _)| self.field(value));
            let resolution = if target.is_some() {
                "semantic"
            } else {
                "unresolved"
            };
            self.emit(
                &owner,
                target,
                "field_access",
                &node,
                resolution,
                (resolution == "unresolved").then_some("pattern field inference failed"),
            );
        }
        if let Some(pattern) = ast::TupleStructPat::cast(node.clone()) {
            let fields = self.sema.resolve_tuple_struct_pat_fields(&pattern);
            let patterns: Vec<_> = pattern.fields().collect();
            let rest = patterns
                .iter()
                .position(|pattern| matches!(pattern, ast::Pat::RestPat(_)));
            for (index, pattern) in patterns.iter().enumerate() {
                if Some(index) == rest {
                    continue;
                }
                let target = fields.as_ref().and_then(|fields| {
                    let position = if rest.is_some_and(|rest| index > rest) {
                        fields.len().checked_sub(patterns.len() - index)?
                    } else {
                        index
                    };
                    fields.get(position).map(|(field, _)| *field)
                });
                let target = target.map(|field| self.field(field));
                let resolution = if target.is_some() {
                    "semantic"
                } else {
                    "unresolved"
                };
                self.emit(
                    &owner,
                    target,
                    "field_access",
                    pattern.syntax(),
                    resolution,
                    (resolution == "unresolved")
                        .then_some("positional pattern field inference failed"),
                );
            }
        }
        // Operator syntax can select an overloaded trait method without spelling its name.
        let operator = if let Some(expr) = ast::BinExpr::cast(node.clone()) {
            self.sema.resolve_bin_expr(&expr)
        } else if let Some(expr) = ast::PrefixExpr::cast(node.clone()) {
            self.sema.resolve_prefix_expr(&expr)
        } else if let Some(expr) = ast::IndexExpr::cast(node.clone()) {
            self.sema.resolve_index_expr(&expr)
        } else if let Some(expr) = ast::AwaitExpr::cast(node.clone()) {
            self.sema.resolve_await_to_poll(&expr)
        } else if let Some(expr) = ast::TryExpr::cast(node.clone()) {
            self.sema.resolve_try_expr(&expr)
        } else {
            None
        };
        if let Some(operator) = operator {
            let target = self.definition(operator.into());
            self.emit(&owner, Some(target), "operator", &node, "semantic", None);
        }
        self.collect_dispatch(&node, &owner);
        self.collect_formatting(&node, &owner);
        for child in node.children() {
            self.walk(child, &owner, depth);
        }
    }
}

fn path_kind(node: &SyntaxNode) -> &'static str {
    let mut in_type = false;
    for parent in node.ancestors().skip(1) {
        if let Some(call) = ast::CallExpr::cast(parent.clone()) {
            if in_type {
                break;
            }
            if call
                .expr()
                .is_some_and(|expr| expr.syntax().text_range().contains_range(node.text_range()))
            {
                return "call";
            }
            break;
        }
        if let Some(record) = ast::RecordExpr::cast(parent.clone()) {
            if in_type {
                break;
            }
            if record
                .path()
                .is_some_and(|path| path.syntax().text_range().contains_range(node.text_range()))
            {
                return "construct";
            }
            break;
        }
        if ast::TypeBound::can_cast(parent.kind()) {
            return "trait_bound";
        }
        if ast::RecordField::can_cast(parent.kind()) || ast::TupleField::can_cast(parent.kind()) {
            return "field_type";
        }
        if ast::Param::can_cast(parent.kind()) || ast::RetType::can_cast(parent.kind()) {
            return "signature";
        }
        if ast::PathType::can_cast(parent.kind()) {
            in_type = true;
        }
        if ast::Expr::can_cast(parent.kind()) && !ast::PathExpr::can_cast(parent.kind()) {
            break;
        }
        if ast::BlockExpr::can_cast(parent.kind()) {
            break;
        }
    }
    if in_type { "type" } else { "value" }
}

fn short_hash(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))[..12].into()
}
