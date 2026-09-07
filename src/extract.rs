use crate::model::{ActualUse, Snapshot, Source};
use proc_macro2::Span;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use syn::{
    Item, UseTree,
    spanned::Spanned,
    visit::{self, Visit},
};

struct Unit {
    module: String,
    crate_id: String,
    file: PathBuf,
    items: Vec<Item>,
}

struct Scanner {
    snapshot: Snapshot,
    units: Vec<Unit>,
    aliases: BTreeMap<String, String>,
    dependencies: BTreeMap<String, BTreeMap<String, String>>,
    public_names: BTreeSet<String>,
    public_globs: Vec<(String, String)>,
    active_files: BTreeSet<PathBuf>,
    root: PathBuf,
}

pub fn analyze(input: &Path) -> Result<Snapshot, Box<dyn Error>> {
    let input = fs::canonicalize(input)?;
    let mut scanner = Scanner {
        snapshot: Snapshot::default(),
        units: Vec::new(),
        aliases: BTreeMap::new(),
        dependencies: BTreeMap::new(),
        public_names: BTreeSet::new(),
        public_globs: Vec::new(),
        active_files: BTreeSet::new(),
        root: if input.is_file() {
            input.parent().unwrap().into()
        } else {
            input.clone()
        },
    };
    scanner
        .snapshot
        .insert("workspace", None, "workspace", "workspace", None);
    if input.extension().is_some_and(|e| e == "rs") {
        scanner
            .snapshot
            .insert("crate", Some("workspace"), "crate", "crate", None);
        scanner.load_file(&input, "crate", "crate", input.parent().unwrap())?;
    } else {
        let manifest = if input.is_dir() {
            input.join("Cargo.toml")
        } else {
            input
        };
        let output = Command::new("cargo")
            .args([
                "metadata",
                "--offline",
                "--no-deps",
                "--format-version",
                "1",
                "--manifest-path",
            ])
            .arg(&manifest)
            .output()?;
        if !output.status.success() {
            return Err(format!(
                "cargo metadata failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        let metadata: Value = serde_json::from_slice(&output.stdout)?;
        scanner.root = PathBuf::from(
            metadata["workspace_root"]
                .as_str()
                .ok_or("metadata has no workspace root")?,
        );
        let members = metadata["workspace_members"]
            .as_array()
            .ok_or("metadata has no members")?;
        let packages = metadata["packages"]
            .as_array()
            .ok_or("metadata has no packages")?;
        let mut libraries = BTreeMap::new();
        for package in packages.iter().filter(|p| members.contains(&p["id"])) {
            for target in package["targets"]
                .as_array()
                .ok_or("package has no targets")?
            {
                if target["kind"].as_array().is_some_and(|kinds| {
                    kinds
                        .iter()
                        .any(|k| matches!(k.as_str(), Some("lib" | "rlib" | "proc-macro")))
                }) {
                    let manifest = PathBuf::from(
                        package["manifest_path"]
                            .as_str()
                            .ok_or("missing manifest path")?,
                    );
                    libraries.insert(
                        fs::canonicalize(manifest.parent().unwrap())?,
                        (
                            format!(
                                "{}:{}:{}",
                                package["name"].as_str().unwrap(),
                                target["kind"][0].as_str().unwrap(),
                                target["name"].as_str().unwrap()
                            ),
                            target["name"].as_str().unwrap().to_string(),
                        ),
                    );
                }
            }
        }
        for package in packages {
            if !members.contains(&package["id"]) {
                continue;
            }
            let name = package["name"].as_str().ok_or("package has no name")?;
            let package_id = format!("package:{name}");
            scanner
                .snapshot
                .insert(&package_id, Some("workspace"), name, "package", None);
            for target in package["targets"]
                .as_array()
                .ok_or("package has no targets")?
            {
                let kind = target["kind"][0].as_str().unwrap_or("unknown");
                let target_name = target["name"].as_str().ok_or("target has no name")?;
                let crate_id = format!("{name}:{kind}:{target_name}");
                let mut dependencies = BTreeMap::new();
                for dependency in package["dependencies"]
                    .as_array()
                    .ok_or("package has no dependencies")?
                {
                    let Some(path) = dependency["path"].as_str() else {
                        continue;
                    };
                    if let Some((library, library_name)) = libraries.get(&fs::canonicalize(path)?) {
                        let import_name = dependency["rename"]
                            .as_str()
                            .map(|name| name.replace('-', "_"))
                            .unwrap_or_else(|| library_name.clone());
                        dependencies.insert(import_name, library.clone());
                    }
                }
                let package_dir = PathBuf::from(package["manifest_path"].as_str().unwrap());
                if let Some((library, import_name)) =
                    libraries.get(&fs::canonicalize(package_dir.parent().unwrap())?)
                    && library != &crate_id
                {
                    dependencies.insert(import_name.clone(), library.clone());
                }
                scanner.dependencies.insert(crate_id.clone(), dependencies);
                let file =
                    PathBuf::from(target["src_path"].as_str().ok_or("target has no source")?);
                scanner
                    .snapshot
                    .insert(&crate_id, Some(&package_id), target_name, "crate", None);
                scanner.load_file(&file, &crate_id, &crate_id, file.parent().unwrap())?;
            }
        }
    }
    scanner.expand_glob_reexports();
    scanner.collect_uses();
    scanner.snapshot.limitations.extend([
        "Syntax-only prototype: local name matches are candidates, not compiler-resolved facts. No purity verdict.".into(),
        "Observes declared type paths, explicit path calls, construction, method-call and field-access syntax. Imports and visibility alone create no uses.".into(),
        "No type inference, macro expansion, cfg evaluation, external dependency analysis, or runtime call graph. Generic/trait resolution and local shadowing are unsupported.".into(),
        "Workspace path dependencies and simple re-exports support syntactic matching only; Cargo declarations alone create no actual-use relationships. All discovered targets and cfg alternatives are scanned.".into(),
        "Public module glob re-exports use known public bindings; private/restricted glob imports and enum globs remain unresolved.".into(),
        "Fields and methods are presented under their types; actual uses are aggregated by owning type, with member/source evidence. Free functions retain their own identity.".into(),
    ]);
    scanner.snapshot.limitations.sort();
    scanner.snapshot.limitations.dedup();
    scanner.snapshot.uses.sort_by(|a, b| {
        (&a.from, &a.source.file, a.source.line, &a.kind, &a.spelling).cmp(&(
            &b.from,
            &b.source.file,
            b.source.line,
            &b.kind,
            &b.spelling,
        ))
    });
    Ok(scanner.snapshot)
}

impl Scanner {
    fn source(&self, file: &Path, span: Span) -> Source {
        Source {
            file: file
                .strip_prefix(&self.root)
                .unwrap_or(file)
                .display()
                .to_string(),
            line: span.start().line,
        }
    }

    fn load_file(
        &mut self,
        file: &Path,
        module: &str,
        crate_id: &str,
        module_dir: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let file = fs::canonicalize(file)?;
        if !self.active_files.insert(file.clone()) {
            return Err(format!("recursive module file: {}", file.display()).into());
        }
        let ast = match syn::parse_file(&fs::read_to_string(&file)?) {
            Ok(ast) => ast,
            Err(error) => {
                self.snapshot
                    .limitations
                    .push(format!("Could not parse {}: {error}", file.display()));
                self.active_files.remove(&file);
                return Ok(());
            }
        };
        self.load_items(ast.items, &file, module, crate_id, module_dir)?;
        self.active_files.remove(&file);
        Ok(())
    }

    fn load_items(
        &mut self,
        items: Vec<Item>,
        file: &Path,
        module: &str,
        crate_id: &str,
        module_dir: &Path,
    ) -> Result<(), Box<dyn Error>> {
        if let Some(dependencies) = self.dependencies.get(crate_id) {
            for (name, target) in dependencies {
                self.aliases
                    .insert(format!("{module}::{name}"), target.clone());
            }
        }
        for item in &items {
            let declaration = match item {
                Item::Struct(n) => Some((&n.ident, "struct", &n.vis)),
                Item::Enum(n) => Some((&n.ident, "enum", &n.vis)),
                Item::Trait(n) => Some((&n.ident, "trait", &n.vis)),
                Item::Type(n) => Some((&n.ident, "type_alias", &n.vis)),
                Item::Fn(n) => Some((&n.sig.ident, "function", &n.vis)),
                Item::Mod(n) => Some((&n.ident, "module", &n.vis)),
                _ => None,
            };
            if let Some((name, kind, visibility)) = declaration {
                let id = format!("{module}::{name}");
                if matches!(visibility, syn::Visibility::Public(_)) {
                    self.public_names.insert(id.clone());
                }
                if self.snapshot.elements.contains_key(&id) {
                    self.snapshot.limitations.push(format!(
                        "Duplicate declaration {id}; conditional alternatives are not resolved."
                    ));
                }
                self.snapshot.insert(
                    &id,
                    Some(module),
                    &name.to_string(),
                    kind,
                    Some(self.source(file, name.span())),
                );
            }
            if let Item::Use(n) = item {
                self.add_import(
                    &n.tree,
                    String::new(),
                    module,
                    crate_id,
                    matches!(n.vis, syn::Visibility::Public(_)),
                );
            }
            if let Item::Mod(n) = item {
                let id = format!("{module}::{}", n.ident);
                if let Some((_, children)) = &n.content {
                    self.load_items(
                        children.clone(),
                        file,
                        &id,
                        crate_id,
                        &module_dir.join(n.ident.to_string()),
                    )?;
                } else if n.attrs.iter().any(|a| a.path().is_ident("path")) {
                    self.snapshot
                        .limitations
                        .push(format!("Skipped #[path] module {id}."));
                } else {
                    let direct = module_dir.join(format!("{}.rs", n.ident));
                    let nested = module_dir.join(n.ident.to_string()).join("mod.rs");
                    let path = if direct.exists() { direct } else { nested };
                    if path.exists() {
                        self.load_file(
                            &path,
                            &id,
                            crate_id,
                            &module_dir.join(n.ident.to_string()),
                        )?;
                    } else {
                        self.snapshot
                            .limitations
                            .push(format!("Missing source for module {id}."));
                    }
                }
            }
            if matches!(item, Item::Macro(_)) {
                self.snapshot
                    .limitations
                    .push(format!("Unexpanded item macro in {module}."));
            }
        }
        self.units.push(Unit {
            module: module.into(),
            crate_id: crate_id.into(),
            file: file.into(),
            items,
        });
        Ok(())
    }

    fn add_import(
        &mut self,
        tree: &UseTree,
        prefix: String,
        module: &str,
        crate_id: &str,
        public: bool,
    ) {
        match tree {
            UseTree::Path(p) => self.add_import(
                &p.tree,
                format!("{prefix}{}::", p.ident),
                module,
                crate_id,
                public,
            ),
            UseTree::Group(g) => {
                for item in &g.items {
                    self.add_import(item, prefix.clone(), module, crate_id, public);
                }
            }
            UseTree::Name(n) => {
                let (name, path) = if n.ident == "self" {
                    let path = prefix.trim_end_matches("::");
                    (
                        path.rsplit("::").next().unwrap_or("self").to_string(),
                        path.to_string(),
                    )
                } else {
                    (n.ident.to_string(), format!("{prefix}{}", n.ident))
                };
                if public {
                    self.public_names.insert(format!("{module}::{name}"));
                }
                self.aliases.insert(
                    format!("{module}::{name}"),
                    normalize(module, crate_id, &path),
                );
            }
            UseTree::Rename(n) => {
                if public {
                    self.public_names.insert(format!("{module}::{}", n.rename));
                }
                self.aliases.insert(
                    format!("{module}::{}", n.rename),
                    normalize(module, crate_id, &format!("{prefix}{}", n.ident)),
                );
            }
            UseTree::Glob(_) if public => self.public_globs.push((
                module.into(),
                normalize(module, crate_id, prefix.trim_end_matches("::")),
            )),
            UseTree::Glob(_) => self
                .snapshot
                .limitations
                .push(format!("Glob import in {module} is not resolved.")),
        }
    }

    fn expand_glob_reexports(&mut self) {
        let mut exports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for name in &self.public_names {
            if let Some(target) = resolve_path(&self.snapshot, &self.aliases, name.clone()) {
                exports.entry(name.clone()).or_default().insert(target);
            }
        }
        let mut rules = Vec::new();
        for (module, path) in &self.public_globs {
            match resolve_path(&self.snapshot, &self.aliases, path.clone()) {
                Some(target)
                    if matches!(
                        self.snapshot.elements[&target].kind.as_str(),
                        "module" | "crate"
                    ) =>
                {
                    rules.push((module.clone(), target))
                }
                _ => self.snapshot.limitations.push(format!(
                    "Unresolved public glob re-export {path}::* in {module}."
                )),
            }
        }

        // Propagate sets of definitions so cycles terminate and collisions never pick a winner.
        loop {
            let mut additions = Vec::new();
            for (module, source) in &rules {
                for (binding, targets) in &exports {
                    let Some((parent, name)) = binding.rsplit_once("::") else {
                        continue;
                    };
                    if parent != source {
                        continue;
                    }
                    let destination = format!("{module}::{name}");
                    if self.snapshot.elements.contains_key(&destination)
                        || self.aliases.contains_key(&destination)
                    {
                        continue;
                    }
                    additions.push((destination, targets.clone()));
                }
            }
            let mut changed = false;
            for (binding, targets) in additions {
                let existing = exports.entry(binding).or_default();
                let before = existing.len();
                existing.extend(targets);
                changed |= existing.len() != before;
            }
            if !changed {
                break;
            }
        }
        for (binding, targets) in exports {
            if self.snapshot.elements.contains_key(&binding) || self.aliases.contains_key(&binding)
            {
                continue;
            }
            if targets.len() == 1 {
                self.aliases
                    .insert(binding, targets.into_iter().next().unwrap());
            } else {
                self.snapshot
                    .limitations
                    .push(format!("Ambiguous public glob re-export for {binding}."));
            }
        }
    }

    fn collect_uses(&mut self) {
        let units = std::mem::take(&mut self.units);
        // Resolve impl owners after all module declarations and imports are known.
        for unit in &units {
            for item in &unit.items {
                let (owner, fields) = match item {
                    Item::Struct(n) => (format!("{}::{}", unit.module, n.ident), Some(&n.fields)),
                    _ => (String::new(), None),
                };
                if let Some(fields) = fields {
                    for (index, field) in fields.iter().enumerate() {
                        let name = field
                            .ident
                            .as_ref()
                            .map(ToString::to_string)
                            .unwrap_or_else(|| index.to_string());
                        self.snapshot.insert(
                            &format!("{owner}::{name}"),
                            Some(&owner),
                            &name,
                            "field",
                            Some(self.source(&unit.file, field.span())),
                        );
                    }
                }
                if let Item::Impl(n) = item {
                    if n.trait_.is_some() {
                        self.snapshot.limitations.push(format!(
                            "Trait impl in {} is not analyzed yet.",
                            unit.module
                        ));
                        continue;
                    }
                    if let syn::Type::Path(ty) = &*n.self_ty {
                        if let Some(owner) = resolve(
                            &self.snapshot,
                            &self.aliases,
                            &unit.module,
                            &unit.crate_id,
                            &path_text(&ty.path),
                            None,
                        ) {
                            for member in &n.items {
                                if let syn::ImplItem::Fn(method) = member {
                                    self.snapshot.insert(
                                        &format!("{owner}::{}", method.sig.ident),
                                        Some(&owner),
                                        &method.sig.ident.to_string(),
                                        "method",
                                        Some(self.source(&unit.file, method.sig.ident.span())),
                                    );
                                }
                            }
                        } else {
                            self.snapshot
                                .limitations
                                .push(format!("Unresolved impl owner in {}.", unit.module));
                        }
                    }
                }
            }
        }
        for unit in &units {
            for item in &unit.items {
                let owner = match item {
                    Item::Struct(n) => Some(format!("{}::{}", unit.module, n.ident)),
                    Item::Enum(n) => Some(format!("{}::{}", unit.module, n.ident)),
                    Item::Type(n) => Some(format!("{}::{}", unit.module, n.ident)),
                    Item::Trait(n) => Some(format!("{}::{}", unit.module, n.ident)),
                    Item::Fn(n) => Some(format!("{}::{}", unit.module, n.sig.ident)),
                    Item::Impl(n) if n.trait_.is_none() => {
                        if let syn::Type::Path(ty) = &*n.self_ty {
                            resolve(
                                &self.snapshot,
                                &self.aliases,
                                &unit.module,
                                &unit.crate_id,
                                &path_text(&ty.path),
                                None,
                            )
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                let Some(owner) = owner else {
                    continue;
                };
                let mut visitor = Uses {
                    snapshot: &self.snapshot,
                    aliases: &self.aliases,
                    unit,
                    root: &self.root,
                    owner,
                    member: None,
                    kind: "type",
                    found: Vec::new(),
                };
                // Impl headers declare ownership; they are not a type's use of itself.
                if let Item::Impl(n) = item {
                    for member in &n.items {
                        if let syn::ImplItem::Fn(method) = member {
                            visitor.member = Some(method.sig.ident.to_string());
                            visitor.kind = "signature";
                            visitor.visit_signature(&method.sig);
                            visitor.kind = "body_type";
                            visitor.visit_block(&method.block);
                        }
                    }
                } else if let Item::Fn(n) = item {
                    visitor.kind = "signature";
                    visitor.visit_signature(&n.sig);
                    visitor.kind = "body_type";
                    visitor.visit_block(&n.block);
                } else {
                    visitor.visit_item(item);
                }
                self.snapshot.uses.extend(visitor.found);
            }
        }
    }
}

fn path_text(path: &syn::Path) -> String {
    let prefix = if path.leading_colon.is_some() {
        "::"
    } else {
        ""
    };
    format!(
        "{prefix}{}",
        path.segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::")
    )
}

fn normalize(module: &str, crate_id: &str, path: &str) -> String {
    match path {
        "crate" => return crate_id.into(),
        "self" => return module.into(),
        "super" => {
            return module
                .rsplit_once("::")
                .map(|(parent, _)| parent)
                .unwrap_or(crate_id)
                .into();
        }
        _ => {}
    }
    if let Some(tail) = path.strip_prefix("crate::") {
        return format!("{crate_id}::{tail}");
    }
    if let Some(tail) = path.strip_prefix("self::") {
        return format!("{module}::{tail}");
    }
    let (mut parent, mut tail) = (module, path);
    while let Some(rest) = tail.strip_prefix("super::") {
        parent = parent.rsplit_once("::").map(|(p, _)| p).unwrap_or(crate_id);
        tail = rest;
    }
    format!("{parent}::{tail}")
}

fn resolve(
    snapshot: &Snapshot,
    aliases: &BTreeMap<String, String>,
    module: &str,
    crate_id: &str,
    spelling: &str,
    owner: Option<&str>,
) -> Option<String> {
    if spelling.starts_with("::") {
        return None;
    }
    let path = if spelling == "Self" {
        owner?.to_string()
    } else if let Some(tail) = spelling.strip_prefix("Self::") {
        format!("{}::{tail}", owner?)
    } else {
        normalize(module, crate_id, spelling)
    };
    resolve_path(snapshot, aliases, path)
}

fn resolve_path(
    snapshot: &Snapshot,
    aliases: &BTreeMap<String, String>,
    mut path: String,
) -> Option<String> {
    let mut seen = BTreeSet::new();
    while seen.insert(path.clone()) {
        if snapshot.elements.contains_key(&path) {
            return Some(path);
        }
        let mut prefix = path.as_str();
        let mut replacement = None;
        loop {
            if let Some(target) = aliases.get(prefix) {
                replacement = Some(format!("{target}{}", &path[prefix.len()..]));
                break;
            }
            match prefix.rsplit_once("::") {
                Some((parent, _)) => prefix = parent,
                None => break,
            }
        }
        path = replacement?;
        if seen.len() > 32 {
            return None;
        }
    }
    None
}

struct Uses<'a> {
    snapshot: &'a Snapshot,
    aliases: &'a BTreeMap<String, String>,
    unit: &'a Unit,
    root: &'a Path,
    owner: String,
    member: Option<String>,
    kind: &'static str,
    found: Vec<ActualUse>,
}

impl Uses<'_> {
    fn record(&mut self, spelling: String, span: Span, kind: &str, resolve_name: bool) {
        if [
            "bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32",
            "i64", "i128", "isize", "f32", "f64",
        ]
        .contains(&spelling.as_str())
        {
            return;
        }
        let mut target = if resolve_name {
            resolve(
                self.snapshot,
                self.aliases,
                &self.unit.module,
                &self.unit.crate_id,
                &spelling,
                Some(&self.owner),
            )
        } else {
            None
        };
        let mut target_member = None;
        if let Some(id) = &target {
            let node = &self.snapshot.elements[id];
            if node.kind == "method" {
                target_member = Some(id.clone());
                target = node.parent.clone();
            }
        }
        // At type granularity, an operation on the owning type is internal.
        if target.as_deref() == Some(&self.owner) {
            return;
        }
        let resolution = if target.is_some() {
            "syntactic_candidate"
        } else {
            "unresolved"
        };
        self.found.push(ActualUse {
            from: self.owner.clone(),
            to: target,
            kind: kind.into(),
            spelling,
            member: self
                .member
                .as_ref()
                .map(|name| format!("{}::{name}", self.owner)),
            target_member,
            source: Source {
                file: self
                    .unit
                    .file
                    .strip_prefix(self.root)
                    .unwrap_or(&self.unit.file)
                    .display()
                    .to_string(),
                line: span.start().line,
            },
            resolution: resolution.into(),
        });
    }
}

impl<'ast> Visit<'ast> for Uses<'_> {
    fn visit_field(&mut self, node: &'ast syn::Field) {
        let previous = (self.kind, self.member.clone());
        self.kind = "field_type";
        self.member = node.ident.as_ref().map(ToString::to_string);
        visit::visit_field(self, node);
        (self.kind, self.member) = previous;
    }

    fn visit_type_path(&mut self, node: &'ast syn::TypePath) {
        self.record(
            path_text(&node.path),
            node.span(),
            self.kind,
            node.qself.is_none(),
        );
        visit::visit_type_path(self, node);
    }

    fn visit_trait_bound(&mut self, node: &'ast syn::TraitBound) {
        self.record(path_text(&node.path), node.span(), "trait_bound", true);
        visit::visit_trait_bound(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = &*node.func {
            self.record(
                path_text(&path.path),
                node.span(),
                "call",
                path.qself.is_none(),
            );
        } else {
            self.record("<computed call>".into(), node.span(), "call", false);
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast syn::ExprMethodCall) {
        self.record(
            format!(".{}()", node.method),
            node.span(),
            "method_call",
            false,
        );
        visit::visit_expr_method_call(self, node);
    }

    fn visit_expr_field(&mut self, node: &'ast syn::ExprField) {
        let member = match &node.member {
            syn::Member::Named(n) => n.to_string(),
            syn::Member::Unnamed(n) => n.index.to_string(),
        };
        self.record(format!(".{member}"), node.span(), "field_access", false);
        visit::visit_expr_field(self, node);
    }

    fn visit_expr_struct(&mut self, node: &'ast syn::ExprStruct) {
        self.record(
            path_text(&node.path),
            node.span(),
            "construct",
            node.qself.is_none(),
        );
        visit::visit_expr_struct(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        self.record(
            format!("{}!", path_text(&node.path)),
            node.span(),
            "macro",
            false,
        );
    }

    fn visit_item_use(&mut self, _node: &'ast syn::ItemUse) {
        // Availability is not actual use. Local imports are not resolved yet.
    }
}
