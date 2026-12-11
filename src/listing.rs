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
    Attribute, AttributeRepr, Crate, Id, Impl, Item, ItemEnum, ReprKind, StructKind, Type,
    VariantKind, Visibility,
};
use serde::{Deserialize, Serialize};

use crate::signature::{self, Keep, Sources};
use crate::types;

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

/// One item of an interface.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub declaration: String,
    /// The module that the item is in, by its path. For an exported item,
    /// this is the module that exports it.
    pub module: String,
    /// The path of the entry that contains this one, such as the struct of a
    /// field or the impl block of a method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// The position of the item in its revision. Siblings come in this order,
    /// which is the order of the source.
    pub order: u64,
    /// The entry is only a container for other entries of its tier, such as
    /// an exported struct with an internal field. It is not part of the tier,
    /// so it is never a change of the tier.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub context: bool,
}

/// The entries of one tier of one crate, by path. The path identifies the
/// item across revisions.
pub type Entries = BTreeMap<String, Entry>;

/// The entries of each tier and crate.
pub type Listing = BTreeMap<(Tier, String), Entries>;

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
            entries: Entries::new(),
            order: 0,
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
    entries: Entries,
    /// The order of the next entry. The walk follows the source order.
    order: u64,
    /// The items of the home crate that the walk reached.
    exported: HashSet<Id>,
    /// The modules that the walk is in. A module can export itself through a
    /// glob, so the walk stops at a module that it is already in.
    stack: HashSet<(usize, Id)>,
}

/// Where an entry goes: its module and its parent.
#[derive(Clone, Copy)]
struct Place<'p> {
    module: &'p str,
    parent: Option<&'p str>,
}

impl Walk<'_> {
    fn insert(&mut self, path: String, declaration: String, place: Place<'_>, context: bool) {
        self.order += 1;
        self.entries.insert(
            path,
            Entry {
                declaration,
                module: place.module.to_owned(),
                parent: place.parent.map(str::to_owned),
                order: self.order,
                context,
            },
        );
    }

    fn module(&mut self, krate: usize, id: &Id, path: &str) {
        if !self.stack.insert((krate, *id)) {
            return;
        }
        let doc = &self.crates[krate].doc;
        if let Some(ItemEnum::Module(module)) = doc.index.get(id).map(|item| &item.inner) {
            // An item of the module hides an item of a glob with the same
            // name, so the globs go first and the items replace their entries.
            let (globs, items): (Vec<&Id>, Vec<&Id>) =
                module.items.iter().partition(|child| is_glob(doc, child));
            for child in globs.into_iter().chain(items) {
                self.child(krate, child, path);
            }
        }
        self.stack.remove(&(krate, *id));
    }

    fn child(&mut self, krate: usize, id: &Id, path: &str) {
        let doc = &self.crates[krate].doc;
        let Some(item) = doc.index.get(id) else {
            return;
        };
        if item.visibility != Visibility::Public {
            return;
        }
        let top = Place {
            module: path,
            parent: None,
        };
        let name = item.name.as_deref().unwrap_or_default();
        let ItemEnum::Use(using) = &item.inner else {
            match &item.inner {
                ItemEnum::Module(_) => self.module(krate, id, &format!("{path}::{name}")),
                _ => self.item(krate, id, &format!("{path}::{name}"), top),
            }
            return;
        };
        let Some((target, target_id)) = self.resolve(krate, using.id.as_ref()) else {
            // The target is outside of the workspace.
            let source = &using.source;
            let (key, declaration) = if using.is_glob {
                let declaration = format!("pub use {source}::*");
                (format!("{path} {declaration}"), declaration)
            } else if using.name == "_" {
                let declaration = format!("pub use {source} as _");
                (format!("{path} {declaration}"), declaration)
            } else if source.rsplit("::").next() == Some(using.name.as_str()) {
                (
                    format!("{path}::{}", using.name),
                    format!("pub use {source}"),
                )
            } else {
                (
                    format!("{path}::{}", using.name),
                    format!("pub use {source} as {}", using.name),
                )
            };
            self.insert(key, declaration, top, false);
            return;
        };
        let target_doc = &self.crates[target].doc;
        let target_item = &target_doc.index[&target_id];
        match (&target_item.inner, using.is_glob) {
            (ItemEnum::Module(_), true) => self.module(target, &target_id, path),
            (ItemEnum::Enum(e), true) => {
                for variant in &e.variants {
                    let name = target_doc.index[variant]
                        .name
                        .as_deref()
                        .unwrap_or_default();
                    self.item(target, variant, &format!("{path}::{name}"), top);
                }
            }
            (ItemEnum::Module(_), false) => {
                self.module(target, &target_id, &format!("{path}::{}", using.name))
            }
            _ => self.item(target, &target_id, &format!("{path}::{}", using.name), top),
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
        // A module and a function can have the same path, so the kind must
        // match too.
        target_doc
            .paths
            .iter()
            .find(|(id, other)| {
                other.crate_id == 0
                    && other.path == summary.path
                    && other.kind == summary.kind
                    && target_doc.index.contains_key(id)
            })
            .map(|(id, _)| (target, *id))
    }

    fn item(&mut self, krate: usize, id: &Id, path: &str, place: Place<'_>) {
        let doc = &self.crates[krate].doc;
        let Some(item) = doc.index.get(id) else {
            return;
        };
        if krate == self.home {
            self.exported.insert(*id);
        }
        let mut declaration = render(self.sources, doc, item);
        // A re-export can give an item another name, which its declaration
        // does not show.
        let name = item.name.as_deref().unwrap_or_default();
        let exported_name = path.rsplit("::").next().unwrap_or_default();
        if place.parent.is_none() && !name.is_empty() && exported_name != name {
            declaration.push_str(&format!(" // as {exported_name}"));
        }
        self.insert(path.to_owned(), declaration, place, false);
        let inside = Place {
            module: place.module,
            parent: Some(path),
        };
        for member in members_of(item) {
            let Some(member_item) = doc.index.get(&member) else {
                continue;
            };
            if is_variant_tuple_field(item, member_item) {
                continue;
            }
            if member_item.visibility == Visibility::Public || inherits_visibility(item) {
                let name = member_item.name.as_deref().unwrap_or_default();
                self.item(krate, &member, &format!("{path}::{name}"), inside);
            }
        }
        let impls: Vec<Id> = match &item.inner {
            // The impls of a trait for the types of the crate are listed with
            // those types.
            ItemEnum::Trait(t) => t
                .implementations
                .iter()
                .filter(|impl_id| {
                    matches!(&doc.index.get(impl_id).map(|i| &i.inner),
                        Some(ItemEnum::Impl(imp)) if impl_owner(doc, imp).is_none())
                })
                .copied()
                .collect(),
            _ => impls_of(item).to_vec(),
        };
        let top = Place {
            module: place.module,
            parent: None,
        };
        for impl_id in impls {
            let Some(impl_item) = doc.index.get(&impl_id) else {
                continue;
            };
            let ItemEnum::Impl(imp) = &impl_item.inner else {
                continue;
            };
            if impl_item.crate_id != 0
                || !is_listed_impl(impl_item, imp)
                || implements_hidden_trait(doc, imp)
            {
                continue;
            }
            if krate == self.home {
                self.exported.insert(impl_id);
            }
            let declaration = render_impl(self.sources, impl_item, imp);
            let block = format!("{path} {declaration}");
            if imp.trait_.is_some() {
                self.insert(block, declaration, top, false);
                continue;
            }
            // Each inherent impl is a block of its own, which shows its
            // generics and bounds.
            for method in &imp.items {
                let Some(method_item) = doc.index.get(method) else {
                    continue;
                };
                if method_item.visibility != Visibility::Public {
                    continue;
                }
                if !self.entries.contains_key(&block) {
                    self.insert(block.clone(), declaration.clone(), top, false);
                }
                let name = method_item.name.as_deref().unwrap_or_default();
                let in_block = Place {
                    module: place.module,
                    parent: Some(&block),
                };
                self.item(krate, method, &format!("{path}::{name}"), in_block);
            }
        }
    }
}

fn is_glob(doc: &Crate, id: &Id) -> bool {
    matches!(doc.index.get(id).map(|item| &item.inner), Some(ItemEnum::Use(u)) if u.is_glob)
}

/// Reports whether an impl is of a trait of the crate that the crate does not
/// export. Such an impl is not part of an exported interface.
fn implements_hidden_trait(doc: &Crate, imp: &Impl) -> bool {
    imp.trait_
        .as_ref()
        .and_then(|path| doc.index.get(&path.id))
        .is_some_and(|t| t.crate_id == 0 && t.visibility != Visibility::Public)
}

/// The internal interface of `doc`: the items that it shares between its
/// modules and does not export.
fn internal(doc: &Crate, exported: &HashSet<Id>, sources: &mut Sources) -> Entries {
    let owners = owners(doc);
    let scope = Scope::new(doc, &owners, sources);
    let order = source_order(doc);
    let mut internal = Internal {
        doc,
        owners: &owners,
        scope: &scope,
        order: &order,
        entries: Entries::new(),
    };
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
                let Some(trait_) = &imp.trait_ else {
                    continue;
                };
                if !is_listed_impl(item, imp) {
                    continue;
                }
                let local_trait = doc.index.contains_key(&trait_.id);
                if local_trait && !scope.is_shared(&trait_.id) {
                    continue;
                }
                // An impl goes with its type, or with its trait if the type is
                // not a type of the crate.
                let owner = match impl_owner(doc, imp) {
                    Some(owner) => owner,
                    None if local_trait => trait_.id,
                    None => continue,
                };
                if !scope.is_shared(&owner) {
                    continue;
                }
                let (Some(path), Some(module)) =
                    (path_of(doc, &owners, &owner), internal.module(&owner))
                else {
                    continue;
                };
                let declaration = render_impl(sources, item, imp);
                internal.insert(
                    format!("{path} {declaration}"),
                    declaration,
                    module,
                    None,
                    id,
                    false,
                );
            }
            _ => {
                let variant_field = owners
                    .get(id)
                    .is_some_and(|owner| is_variant_tuple_field(&doc.index[owner], item));
                if variant_field || in_trait_impl(doc, &owners, id) || !scope.is_shared(id) {
                    continue;
                }
                let (Some(path), Some(module)) = (path_of(doc, &owners, id), internal.module(id))
                else {
                    continue;
                };
                let parent = internal.parent(id, sources);
                let declaration = render(sources, doc, item);
                internal.insert(path, declaration, module, parent, id, false);
            }
        }
    }
    internal.entries
}

/// The entries of the internal interface of a crate, with the containers that
/// they need.
struct Internal<'a> {
    doc: &'a Crate,
    owners: &'a HashMap<Id, Id>,
    scope: &'a Scope<'a>,
    order: &'a HashMap<Id, u64>,
    entries: Entries,
}

impl Internal<'_> {
    fn insert(
        &mut self,
        path: String,
        declaration: String,
        module: String,
        parent: Option<String>,
        id: &Id,
        context: bool,
    ) {
        let order = self.order.get(id).copied().unwrap_or(u64::MAX);
        let entry = Entry {
            declaration,
            module,
            parent,
            order,
            context,
        };
        // A container can be an entry of its own, which wins. Two impls can
        // have the same header, and the first in the source wins, so that the
        // listing does not depend on the order of the rustdoc index.
        let replace = match self.entries.get(&path) {
            None => true,
            Some(existing) => {
                (existing.context, existing.order, &existing.declaration)
                    > (entry.context, entry.order, &entry.declaration)
            }
        };
        if replace {
            self.entries.insert(path, entry);
        }
    }

    /// The path of the module that declares the item.
    fn module(&self, id: &Id) -> Option<String> {
        let module = self.scope.module_of(id)?;
        Some(self.doc.paths.get(&module)?.path.join("::"))
    }

    /// The path of the container of a member, which it adds if it is not an
    /// entry yet. An item of a module has no container.
    fn parent(&mut self, id: &Id, sources: &mut Sources) -> Option<String> {
        let owner = *self.owners.get(id)?;
        let owner_item = &self.doc.index[&owner];
        if let ItemEnum::Impl(imp) = &owner_item.inner {
            // An impl block is part of the interface, because it shows the
            // generics and the bounds of its methods.
            let ty = impl_owner(self.doc, imp)?;
            let declaration = render_impl(sources, owner_item, imp);
            let path = format!("{} {declaration}", path_of(self.doc, self.owners, &ty)?);
            if !self.entries.contains_key(&path) {
                let module = self.module(&ty)?;
                self.insert(path.clone(), declaration, module, None, &owner, false);
            }
            return Some(path);
        }
        let path = path_of(self.doc, self.owners, &owner)?;
        if !self.entries.contains_key(&path) {
            // The container is in another tier, so it is only context here.
            let module = self.module(&owner)?;
            let grandparent = self.parent(&owner, sources);
            let declaration = render(sources, self.doc, owner_item);
            self.insert(path.clone(), declaration, module, grandparent, &owner, true);
        }
        Some(path)
    }
}

/// The position of each item in a walk of the source: each module in order,
/// each item with its members, then its impls with their items.
fn source_order(doc: &Crate) -> HashMap<Id, u64> {
    fn visit(doc: &Crate, id: &Id, order: &mut HashMap<Id, u64>) {
        if order.contains_key(id) {
            return;
        }
        let next = order.len() as u64;
        order.insert(*id, next);
        let Some(item) = doc.index.get(id) else {
            return;
        };
        let mut children: Vec<Id> = match &item.inner {
            ItemEnum::Module(module) => module.items.clone(),
            ItemEnum::Impl(imp) => imp.items.clone(),
            _ => members_of(item),
        };
        children.extend_from_slice(impls_of(item));
        if let ItemEnum::Trait(t) = &item.inner {
            children.extend_from_slice(&t.implementations);
        }
        for child in &children {
            visit(doc, child, order);
        }
    }
    let mut order = HashMap::new();
    visit(doc, &doc.root, &mut order);
    order
}

/// The container of each member: the impl of an impl item, the enum of a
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
    /// The private items of the crate root. Rustdoc shows them as
    /// `pub(crate)`, because they are visible in the whole crate, so only the
    /// source tells them apart.
    private_at_root: HashSet<Id>,
}

impl<'a> Scope<'a> {
    fn new(doc: &'a Crate, owners: &'a HashMap<Id, Id>, sources: &mut Sources) -> Self {
        let mut modules = HashMap::new();
        for (id, item) in &doc.index {
            if let ItemEnum::Module(module) = &item.inner {
                for child in &module.items {
                    modules.insert(*child, *id);
                }
            }
        }
        let mut scope = Scope {
            doc,
            owners,
            modules,
            private_at_root: HashSet::new(),
        };
        let private_at_root = doc
            .index
            .iter()
            .filter(|(id, item)| {
                item.crate_id == 0
                    && item.visibility == Visibility::Crate
                    && scope.module_of(id) == Some(doc.root)
            })
            .filter(|(_, item)| {
                let declaration = item
                    .span
                    .as_ref()
                    .and_then(|span| sources.declaration(span, Keep::Signature));
                !declaration.is_some_and(|d| signature::has_visibility(&d))
            })
            .map(|(id, _)| *id)
            .collect();
        scope.private_at_root = private_at_root;
        scope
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
            Visibility::Public => true,
            Visibility::Crate => !self.private_at_root.contains(id),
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

/// Reports whether `member` is a field of the tuple variant `owner`. The
/// declaration of the variant shows these fields.
fn is_variant_tuple_field(owner: &Item, member: &Item) -> bool {
    matches!(owner.inner, ItemEnum::Variant(_))
        && member
            .name
            .as_deref()
            .is_some_and(|name| name.parse::<usize>().is_ok())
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

/// The declaration of an item, after the attributes that are part of its
/// interface. The attributes of a type include the traits that it derives.
fn render(sources: &mut Sources, doc: &Crate, item: &Item) -> String {
    let mut parts = attributes(doc, item);
    parts.push(render_item(sources, item));
    parts.join(" ")
}

/// The attributes that change how other code can use the item.
fn attributes(doc: &Crate, item: &Item) -> Vec<String> {
    let mut attributes = Vec::new();
    let derives = derives(doc, item);
    if !derives.is_empty() {
        attributes.push(format!("#[derive({})]", derives.join(", ")));
    }
    for attribute in &item.attrs {
        match attribute {
            Attribute::NonExhaustive => attributes.push("#[non_exhaustive]".to_owned()),
            Attribute::MustUse { .. } => attributes.push("#[must_use]".to_owned()),
            Attribute::Repr(repr) => attributes.extend(render_repr(repr)),
            _ => {}
        }
    }
    if item.deprecation.is_some() {
        attributes.push("#[deprecated]".to_owned());
    }
    attributes
}

fn render_repr(repr: &AttributeRepr) -> Option<String> {
    let mut parts = Vec::new();
    match repr.kind {
        ReprKind::Rust => {}
        ReprKind::C => parts.push("C".to_owned()),
        ReprKind::Transparent => parts.push("transparent".to_owned()),
        ReprKind::Simd => parts.push("simd".to_owned()),
    }
    parts.extend(repr.int.clone());
    parts.extend(repr.align.map(|n| format!("align({n})")));
    parts.extend(repr.packed.map(|n| format!("packed({n})")));
    (!parts.is_empty()).then(|| format!("#[repr({})]", parts.join(", ")))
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
    let keep = match item.inner {
        ItemEnum::Constant { .. } | ItemEnum::Static(_) => Keep::All,
        ItemEnum::TypeAlias(_) | ItemEnum::Variant(_) => Keep::Value,
        _ => Keep::Signature,
    };
    let declaration = item
        .span
        .as_ref()
        .and_then(|span| sources.declaration(span, keep));
    match declaration {
        Some(declaration) if !declaration.is_empty() => match &item.inner {
            // The fields of a tuple struct have entries of their own, which
            // show their visibility.
            ItemEnum::Struct(s) if matches!(s.kind, StructKind::Tuple(_)) => {
                signature::without_tuple_fields(&declaration).to_owned()
            }
            _ => declaration,
        },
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

/// The declaration of a trait impl. An impl that a macro generates has the
/// macro call as its source, so it renders from the rustdoc data.
fn render_impl(sources: &mut Sources, item: &Item, imp: &Impl) -> String {
    let declaration = item
        .span
        .as_ref()
        .and_then(|span| sources.declaration(span, Keep::Signature));
    match declaration {
        Some(d) if d.starts_with("impl") || d.starts_with("unsafe impl") => d,
        _ => types::impl_header(imp),
    }
}
