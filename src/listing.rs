//! Sorts the items of a workspace into interface tiers.
//!
//! Each item of an interface becomes one entry: a path, which identifies the
//! item across revisions, and its declaration. An item is in at most one
//! tier of its crate:
//!
//! - The user interface is what the user crate exports, following its
//!   re-exports into the other crates.
//! - A crate interface is what one of the other crates exports.
//! - The internal interface of a crate is the items that it shares between
//!   its modules: `pub(crate)`, `pub(super)`, and `pub(in ..)` items, and
//!   `pub` items that its root does not export.

use std::collections::{BTreeMap, HashMap, HashSet};

use rustdoc_types::{
    Attribute, Crate, Id, Impl, Item, ItemEnum, StructKind, Type, VariantKind, Visibility,
};
use serde::{Deserialize, Serialize};

use crate::signature::Sources;

/// How widely the items of an entry are visible.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    User,
    Crate,
    Internal,
}

impl Tier {
    pub fn title(self) -> &'static str {
        match self {
            Tier::User => "User interface",
            Tier::Crate => "Crate interfaces",
            Tier::Internal => "Internal interfaces",
        }
    }
}

/// The rustdoc output of one library crate of the workspace.
pub struct CrateDoc {
    /// The name of the package.
    pub package: String,
    pub doc: Crate,
}

/// The entries of each tier and crate. A path maps to its declaration.
pub type Listing = BTreeMap<(Tier, String), BTreeMap<String, String>>;

/// Sorts the items of `crates` into tiers. The exports of `user_crate`, a
/// package name, are the user interface.
pub fn list(crates: &[CrateDoc], user_crate: Option<&str>, sources: &mut Sources) -> Listing {
    let by_name: HashMap<&str, usize> = crates
        .iter()
        .enumerate()
        .map(|(index, krate)| (crate_name(&krate.doc), index))
        .collect();
    let mut listing = Listing::new();
    for (index, krate) in crates.iter().enumerate() {
        let tier = if user_crate == Some(krate.package.as_str()) {
            Tier::User
        } else {
            Tier::Crate
        };
        let mut walk = Walk {
            crates,
            home: index,
            by_name: &by_name,
            sources,
            entries: BTreeMap::new(),
            exported: HashSet::new(),
            stack: HashSet::new(),
        };
        let root = crate_name(&krate.doc).to_owned();
        walk.module(index, &krate.doc.root, &root);
        let exported = std::mem::take(&mut walk.exported);
        listing.insert((tier, krate.package.clone()), walk.entries);
        let internal = internal(&krate.doc, &exported, sources);
        listing.insert((Tier::Internal, krate.package.clone()), internal);
    }
    listing.retain(|_, entries| !entries.is_empty());
    listing
}

fn crate_name(doc: &Crate) -> &str {
    doc.index[&doc.root].name.as_deref().unwrap_or_default()
}

/// A walk of the exports of one crate.
struct Walk<'a> {
    crates: &'a [CrateDoc],
    by_name: &'a HashMap<&'a str, usize>,
    sources: &'a mut Sources,
    /// The crate whose exports the walk lists.
    home: usize,
    entries: BTreeMap<String, String>,
    /// The items of the home crate that the walk reached.
    exported: HashSet<Id>,
    /// The modules that the walk is in. A module can export itself through a
    /// glob, so the walk stops at a module that it is already in.
    stack: HashSet<(usize, Id)>,
}

impl Walk<'_> {
    fn module(&mut self, krate: usize, id: &Id, path: &str) {
        if !self.stack.insert((krate, *id)) {
            return;
        }
        self.module_items(krate, id, path);
        self.stack.remove(&(krate, *id));
    }

    fn module_items(&mut self, krate: usize, id: &Id, path: &str) {
        let doc = &self.crates[krate].doc;
        let Some(ItemEnum::Module(module)) = doc.index.get(id).map(|item| &item.inner) else {
            return;
        };
        for child in &module.items {
            let Some(item) = doc.index.get(child) else {
                continue;
            };
            if item.visibility != Visibility::Public {
                continue;
            }
            let name = item.name.as_deref().unwrap_or_default();
            match &item.inner {
                ItemEnum::Module(_) => self.module(krate, child, &format!("{path}::{name}")),
                ItemEnum::Use(using) => match self.resolve(krate, using.id.as_ref()) {
                    Some((target, target_id)) if using.is_glob => {
                        self.module(target, &target_id, path)
                    }
                    Some((target, target_id)) => {
                        let name = &using.name;
                        let path = format!("{path}::{name}");
                        if is_module(&self.crates[target].doc, &target_id) {
                            self.module(target, &target_id, &path);
                        } else {
                            self.item(target, &target_id, &path);
                        }
                    }
                    None => {
                        let path = format!("{path}::{}", using.name);
                        let declaration = format!("pub use {}", using.source);
                        self.entries.insert(path, declaration);
                    }
                },
                _ => self.item(krate, child, &format!("{path}::{name}")),
            }
        }
    }

    /// The crate and the item that a `use` refers to, if the item is in the
    /// workspace.
    fn resolve(&self, krate: usize, id: Option<&Id>) -> Option<(usize, Id)> {
        let doc = &self.crates[krate].doc;
        let id = id?;
        if doc.index.get(id).is_some_and(|item| item.crate_id == 0) {
            return Some((krate, *id));
        }
        let summary = doc.paths.get(id)?;
        let name = &doc.external_crates.get(&summary.crate_id)?.name;
        let target = *self.by_name.get(name.as_str())?;
        let target_doc = &self.crates[target].doc;
        let target_id = target_doc
            .paths
            .iter()
            .find(|(id, other)| {
                other.crate_id == 0
                    && other.path == summary.path
                    && target_doc.index.contains_key(id)
            })
            .map(|(id, _)| *id)
            .or_else(|| (summary.path.len() == 1).then_some(target_doc.root))?;
        Some((target, target_id))
    }

    fn item(&mut self, krate: usize, id: &Id, path: &str) {
        let doc = &self.crates[krate].doc;
        let Some(item) = doc.index.get(id) else {
            return;
        };
        if krate == self.home {
            self.exported.insert(*id);
        }
        let declaration = render(self.sources, doc, item);
        self.entries.insert(path.to_owned(), declaration);
        let mut members: Vec<(String, Id)> = Vec::new();
        for member in members_of(item) {
            let Some(member_item) = doc.index.get(&member) else {
                continue;
            };
            let name = member_item.name.as_deref().unwrap_or_default();
            // The declaration of a tuple struct or variant shows its fields.
            if name.parse::<usize>().is_ok() {
                continue;
            }
            if member_item.visibility == Visibility::Public || inherits_visibility(item) {
                members.push((format!("{path}::{name}"), member));
            }
        }
        for (member_path, member) in members {
            self.item(krate, &member, &member_path);
        }
        for impl_id in impls_of(item) {
            let Some(impl_item) = doc.index.get(impl_id) else {
                continue;
            };
            let ItemEnum::Impl(imp) = &impl_item.inner else {
                continue;
            };
            if !is_listed_impl(impl_item, imp) {
                continue;
            }
            if krate == self.home {
                self.exported.insert(*impl_id);
            }
            if imp.trait_.is_some() {
                let declaration = render_impl(self.sources, impl_item, imp);
                self.entries
                    .insert(format!("{path} {declaration}"), String::new());
                continue;
            }
            for method in &imp.items {
                let Some(method_item) = doc.index.get(method) else {
                    continue;
                };
                if method_item.visibility == Visibility::Public {
                    let name = method_item.name.as_deref().unwrap_or_default();
                    self.item(krate, method, &format!("{path}::{name}"));
                }
            }
        }
    }
}

/// The internal interface of `krate`: the items that it shares between its
/// modules and does not export.
fn internal(
    doc: &Crate,
    exported: &HashSet<Id>,
    sources: &mut Sources,
) -> BTreeMap<String, String> {
    let owners = owners(doc);
    let scope = Scope::new(doc, &owners);
    let mut entries = BTreeMap::new();
    for (id, item) in &doc.index {
        if item.crate_id != 0 || exported.contains(id) {
            continue;
        }
        match &item.inner {
            ItemEnum::Module(_)
            | ItemEnum::Use(_)
            | ItemEnum::ExternCrate { .. }
            | ItemEnum::Primitive(_) => continue,
            ItemEnum::Impl(imp) => {
                if !is_listed_impl(item, imp) || imp.trait_.is_none() {
                    continue;
                }
                let Some(owner) = impl_owner(doc, imp) else {
                    continue;
                };
                if !scope.is_shared(&owner) {
                    continue;
                }
                let Some(path) = path_of(doc, &owners, &owner) else {
                    continue;
                };
                let declaration = render_impl(sources, item, imp);
                entries.insert(format!("{path} {declaration}"), String::new());
            }
            _ => {
                let tuple_field = matches!(item.inner, ItemEnum::StructField(_))
                    && item
                        .name
                        .as_deref()
                        .is_some_and(|name| name.parse::<usize>().is_ok());
                if tuple_field || in_trait_impl(doc, &owners, id) || !scope.is_shared(id) {
                    continue;
                }
                let Some(path) = path_of(doc, &owners, id) else {
                    continue;
                };
                entries.insert(path, render(sources, doc, item));
            }
        }
    }
    entries
}

/// The container of each member: the type of an impl item, the enum of a
/// variant, the struct or variant of a field, and the trait of a trait item.
fn owners(doc: &Crate) -> HashMap<Id, Id> {
    let mut owners = HashMap::new();
    for (id, item) in &doc.index {
        if item.crate_id != 0 {
            continue;
        }
        if let ItemEnum::Impl(imp) = &item.inner {
            for member in &imp.items {
                owners.insert(*member, *id);
            }
            continue;
        }
        for member in members_of(item) {
            owners.insert(member, *id);
        }
    }
    owners
}

/// Answers which items are visible outside of their module.
struct Scope<'a> {
    doc: &'a Crate,
    owners: &'a HashMap<Id, Id>,
    /// The module that declares each item of a module.
    modules: HashMap<Id, Id>,
}

impl<'a> Scope<'a> {
    fn new(doc: &'a Crate, owners: &'a HashMap<Id, Id>) -> Self {
        let mut modules = HashMap::new();
        for (id, item) in &doc.index {
            if let ItemEnum::Module(module) = &item.inner {
                for child in &module.items {
                    modules.insert(*child, *id);
                }
            }
        }
        Scope {
            doc,
            owners,
            modules,
        }
    }

    /// Reports whether the item is visible outside of its module, and so is
    /// visible to more than its own implementation. A member is visible only
    /// as far as its container is.
    fn is_shared(&self, id: &Id) -> bool {
        let Some(item) = self.doc.index.get(id) else {
            return false;
        };
        let Some(owner) = self.owners.get(id) else {
            return self.own_visibility_is_shared(id, item);
        };
        let owner_item = &self.doc.index[owner];
        match &owner_item.inner {
            ItemEnum::Impl(imp) => {
                self.own_visibility_is_shared(id, item)
                    && impl_owner(self.doc, imp).is_some_and(|ty| self.is_shared(&ty))
            }
            _ if inherits_visibility(owner_item) => self.is_shared(owner),
            _ => self.own_visibility_is_shared(id, item) && self.is_shared(owner),
        }
    }

    /// Reports whether the visibility of the item reaches past its module.
    /// Rustdoc shows a private item as visible in its own module.
    fn own_visibility_is_shared(&self, id: &Id, item: &Item) -> bool {
        match &item.visibility {
            Visibility::Public | Visibility::Crate => true,
            Visibility::Default => false,
            Visibility::Restricted { parent, .. } => self.module_of(id) != Some(*parent),
        }
    }

    /// The module that declares the item, or the item that contains it.
    fn module_of(&self, id: &Id) -> Option<Id> {
        if let Some(module) = self.modules.get(id) {
            return Some(*module);
        }
        let owner = self.owners.get(id)?;
        match &self.doc.index.get(owner)?.inner {
            ItemEnum::Impl(imp) if !self.modules.contains_key(owner) => {
                self.module_of(&impl_owner(self.doc, imp)?)
            }
            _ => self.module_of(owner),
        }
    }
}

fn in_trait_impl(doc: &Crate, owners: &HashMap<Id, Id>, id: &Id) -> bool {
    owners
        .get(id)
        .and_then(|owner| doc.index.get(owner))
        .is_some_and(|owner| matches!(&owner.inner, ItemEnum::Impl(imp) if imp.trait_.is_some()))
}

/// The definition path of an item of `doc`.
fn path_of(doc: &Crate, owners: &HashMap<Id, Id>, id: &Id) -> Option<String> {
    if let Some(summary) = doc.paths.get(id) {
        return Some(summary.path.join("::"));
    }
    let item = doc.index.get(id)?;
    let owner = owners.get(id)?;
    let owner = match &doc.index[owner].inner {
        ItemEnum::Impl(imp) => impl_owner(doc, imp)?,
        _ => *owner,
    };
    let name = item.name.as_deref().unwrap_or_default();
    Some(format!("{}::{name}", path_of(doc, owners, &owner)?))
}

/// The local type that an impl is for.
fn impl_owner(doc: &Crate, imp: &Impl) -> Option<Id> {
    match &imp.for_ {
        Type::ResolvedPath(path) if doc.index.contains_key(&path.id) => Some(path.id),
        _ => None,
    }
}

/// Reports whether the members of `owner` take its visibility, as the
/// variants of an enum, their fields, and the items of a trait do.
fn inherits_visibility(owner: &Item) -> bool {
    matches!(
        owner.inner,
        ItemEnum::Enum(_) | ItemEnum::Variant(_) | ItemEnum::Trait(_)
    )
}

fn is_module(doc: &Crate, id: &Id) -> bool {
    matches!(
        doc.index.get(id).map(|item| &item.inner),
        Some(ItemEnum::Module(_))
    )
}

/// The fields, variants, and trait items of an item.
fn members_of(item: &Item) -> Vec<Id> {
    match &item.inner {
        ItemEnum::Struct(s) => match &s.kind {
            StructKind::Unit => Vec::new(),
            StructKind::Tuple(fields) => fields.iter().flatten().copied().collect(),
            StructKind::Plain { fields, .. } => fields.clone(),
        },
        ItemEnum::Union(u) => u.fields.clone(),
        ItemEnum::Enum(e) => e.variants.clone(),
        ItemEnum::Variant(v) => match &v.kind {
            VariantKind::Plain => Vec::new(),
            VariantKind::Tuple(fields) => fields.iter().flatten().copied().collect(),
            VariantKind::Struct { fields, .. } => fields.clone(),
        },
        ItemEnum::Trait(t) => t.items.clone(),
        _ => Vec::new(),
    }
}

fn impls_of(item: &Item) -> &[Id] {
    match &item.inner {
        ItemEnum::Struct(s) => &s.impls,
        ItemEnum::Enum(e) => &e.impls,
        ItemEnum::Union(u) => &u.impls,
        _ => &[],
    }
}

/// The declaration of an item. The declaration of a type starts with the
/// traits that it derives.
fn render(sources: &mut Sources, doc: &Crate, item: &Item) -> String {
    let declaration = render_item(sources, item);
    let derives = derives(doc, item);
    if derives.is_empty() {
        declaration
    } else {
        format!("#[derive({})] {declaration}", derives.join(", "))
    }
}

/// The traits that a type derives, by name, without the traits that only
/// the compiler sees.
fn derives(doc: &Crate, item: &Item) -> Vec<String> {
    let mut derives: Vec<String> = impls_of(item)
        .iter()
        .filter_map(|id| doc.index.get(id))
        .filter(|impl_item| impl_item.attrs.contains(&Attribute::AutomaticallyDerived))
        .filter_map(|impl_item| match &impl_item.inner {
            ItemEnum::Impl(imp) => imp.trait_.as_ref().map(|path| path.path.clone()),
            _ => None,
        })
        .filter(|name| !name.starts_with("Structural"))
        .collect();
    derives.sort();
    derives.dedup();
    derives
}

fn render_item(sources: &mut Sources, item: &Item) -> String {
    let keep_value = matches!(
        item.inner,
        ItemEnum::Constant { .. } | ItemEnum::Static(_) | ItemEnum::TypeAlias(_)
    );
    let declaration = item
        .span
        .as_ref()
        .and_then(|span| sources.declaration(span, keep_value));
    match declaration {
        Some(declaration) if !declaration.is_empty() => declaration,
        _ => format!(
            "{:?} {}",
            item.inner.item_kind(),
            item.name.as_deref().unwrap_or_default()
        ),
    }
}

/// Reports whether an impl has an entry. A derived impl is part of the
/// declaration of its type, and the impls that rustdoc adds have no source.
fn is_listed_impl(item: &Item, imp: &Impl) -> bool {
    !imp.is_synthetic
        && imp.blanket_impl.is_none()
        && !item.attrs.contains(&Attribute::AutomaticallyDerived)
}

/// The declaration of a trait impl.
fn render_impl(sources: &mut Sources, item: &Item, imp: &Impl) -> String {
    let trait_path = imp
        .trait_
        .as_ref()
        .map(|path| path.path.as_str())
        .unwrap_or_default();
    let declaration = item
        .span
        .as_ref()
        .and_then(|span| sources.declaration(span, false));
    match declaration {
        Some(declaration) if declaration.contains("impl") => declaration,
        _ => format!("impl {trait_path}"),
    }
}
