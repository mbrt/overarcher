//! Runs the tool on the fixture workspace in `tests/fixtures/shop`. The tests
//! need the nightly toolchain that the tool pins.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

type Groups = Vec<(String, String, BTreeMap<String, String>)>;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/shop")
}

fn overarcher(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(dir)
        .args(args)
        .output()
        .expect("run overarcher")
}

fn run(dir: &Path, args: &[&str]) -> String {
    let output = overarcher(dir, &[&["--user-crate", "shop"], args].concat());
    assert!(
        output.status.success(),
        "overarcher failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// The entries of each tier and crate of a JSON listing.
fn listing(dir: &Path) -> Groups {
    let json: Value = serde_json::from_str(&run(dir, &["--format", "json"])).unwrap();
    json.as_array()
        .unwrap()
        .iter()
        .map(|group| {
            let entries = group["entries"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(path, entry)| {
                    (
                        path.clone(),
                        entry["declaration"].as_str().unwrap().to_owned(),
                    )
                })
                .collect();
            (
                group["tier"].as_str().unwrap().to_owned(),
                group["crate"].as_str().unwrap().to_owned(),
                entries,
            )
        })
        .collect()
}

fn entries<'a>(groups: &'a Groups, tier: &str, krate: &str) -> &'a BTreeMap<String, String> {
    groups
        .iter()
        .find(|(t, c, _)| t == tier && c == krate)
        .map(|(_, _, entries)| entries)
        .unwrap_or_else(|| panic!("no {tier} group for {krate}: {groups:?}"))
}

#[track_caller]
fn assert_entry(entries: &BTreeMap<String, String>, path: &str, declaration: &str) {
    assert_eq!(
        entries.get(path).map(String::as_str),
        Some(declaration),
        "{path} in {entries:#?}"
    );
}

#[test]
fn sorts_items_into_tiers() {
    let groups = listing(&fixture());
    let user = entries(&groups, "user", "shop");
    // Re-exports of another crate are part of the user interface.
    assert_entry(
        user,
        "shop::StockItem::new",
        "pub fn new(name: &str) -> Self",
    );
    assert_entry(
        user,
        "shop::ledger::record",
        "pub fn record(change: Change) -> u32",
    );
    assert_entry(user, "shop::Cart::add", "pub fn add(&mut self, item: Item)");

    let stock = entries(&groups, "crate", "stock");
    assert_entry(stock, "stock::Item::new", "pub fn new(name: &str) -> Self");
    assert_entry(stock, "stock::Priced::price", "fn price(&self) -> u64");

    let internal = entries(&groups, "internal", "stock");
    assert_entry(internal, "stock::store::Item::cost", "pub(crate) cost: u64");
    assert_entry(
        internal,
        "stock::ledger::entry::size",
        "pub(super) fn size(change: &Change) -> u32",
    );
    // A `pub` item that the root does not export is internal.
    assert_entry(internal, "stock::store::Shelf", "pub struct Shelf");

    let internal = entries(&groups, "internal", "shop");
    assert_entry(
        internal,
        "shop::cart::Cart::clear",
        "pub(super) fn clear(&mut self)",
    );
    assert_entry(
        internal,
        "shop::audit",
        "pub(crate) fn audit(cart: &Cart) -> bool",
    );

    // Private items are in no tier, also in the crate root, where rustdoc
    // shows them as `pub(crate)`.
    let all: Vec<&String> = groups.iter().flat_map(|(_, _, e)| e.keys()).collect();
    for private in [
        "private_helper",
        "secret",
        "root_private",
        "RootPrivate",
        "Hidden",
    ] {
        assert!(
            !all.iter().any(|path| path.contains(private)),
            "{private}: {all:?}"
        );
    }
    // A package with `publish = false` has no interface.
    assert!(
        !groups.iter().any(|(_, krate, _)| krate == "scripts"),
        "{groups:?}"
    );
}

#[test]
fn follows_each_kind_of_re_export() {
    let groups = listing(&fixture());
    let user = entries(&groups, "user", "shop");
    // A local item hides the item of a glob import with the same name.
    assert_entry(user, "shop::f", "pub fn f() -> u32");
    // A glob import of the variants of an enum exports each variant.
    assert_entry(user, "shop::A", "A");
    assert_entry(user, "shop::B", "B");
    // A module and a function with the same path are both exported.
    assert_entry(user, "shop::dup", "pub fn dup()");
    assert_entry(user, "shop::dup::x", "pub fn x()");
    // The re-exports of other crates show as written.
    for reexport in [
        "shop pub use std::collections::*",
        "shop pub use std::fmt::Write as _",
        "shop pub use std::io::Write as _",
    ] {
        assert_entry(user, reexport, reexport.trim_start_matches("shop "));
    }
}

#[test]
fn shows_what_other_code_can_use() {
    let groups = listing(&fixture());
    let stock = entries(&groups, "crate", "stock");
    assert_entry(stock, "stock::Code", "#[repr(u8)] pub enum Code");
    assert_entry(stock, "stock::Code::Ok", "Ok = 1");
    assert_entry(stock, "stock::Opts", "#[non_exhaustive] pub struct Opts");
    assert_entry(stock, "stock::DEF", "pub const DEF: Opts = Opts { x: 4 }");
    assert_entry(stock, "stock::FMT", "pub const FMT: &str = \"{} items\"");
    // The fields of a tuple struct show only if other code can use them.
    assert_entry(stock, "stock::Count", "pub struct Count");
    assert_entry(stock, "stock::Count::0", "pub u64");
    assert_entry(stock, "stock::Wrap", "pub struct Wrap");
    assert!(!stock.contains_key("stock::Wrap::0"), "{stock:#?}");
    // Each impl that a macro generates has its own entry.
    for from in ["u8", "u16"] {
        let declaration = format!("impl From<{from}> for Count");
        assert_entry(stock, &format!("stock::Count {declaration}"), &declaration);
    }
    // An impl of a trait for a type of another crate goes with the trait.
    assert_entry(
        stock,
        "stock::Priced impl Priced for u32",
        "impl Priced for u32",
    );
}

#[test]
fn shows_each_impl_as_a_block() {
    let report = run(&fixture(), &["--tier", "internal"]);
    for block in [
        "  impl<T> Pair<T> {\n      pub(crate) fn first(&self) -> &T\n  }\n",
        "  impl<T: Clone> Pair<T> {\n      pub(crate) fn cloned(&self) -> T\n  }\n",
    ] {
        assert!(report.contains(block), "{report}");
    }
    assert!(
        report.contains("  pub(crate) struct Pair<T>(\n      pub(crate) T\n  )\n"),
        "{report}"
    );
}

#[test]
fn rejects_an_unknown_user_crate() {
    let output = overarcher(&fixture(), &["--user-crate", "nope"]);
    assert!(!output.status.success());
}

#[test]
fn shows_the_changes_since_a_revision() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("shop");
    copy_dir(&fixture(), &dir);
    git(&dir, &["init", "--quiet"]);
    git(&dir, &["add", "."]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "--quiet",
            "-m",
            "base",
        ],
    );

    let cart = dir.join("shop/src/cart.rs");
    edit(
        &cart,
        "pub fn add(&mut self, item: Item)",
        "pub fn add(&mut self, item: Item, count: u32)",
    );
    edit(
        &cart,
        "self.items.push(item);",
        "for _ in 0..count { self.items.push(item.clone()); }",
    );
    edit(&cart, "self.items.len()", "self.items.iter().count()");
    edit(&cart, "pub(super) fn clear(", "pub(super) fn empty(");
    let stock = dir.join("stock/src/lib.rs");
    edit(
        &stock,
        "pub trait Priced",
        "pub fn restock() {}\n\npub trait Priced",
    );
    edit(&stock, "Ok = 1", "Ok = 7");
    edit(&stock, "Opts { x: 4 }", "Opts { x: 9 }");
    edit(&stock, "\"{} items\"", "\"{} things\"");
    edit(&stock, "#[non_exhaustive]\n", "");

    let json: Value =
        serde_json::from_str(&run(&dir, &["--base", "HEAD", "--format", "json"])).unwrap();
    let groups = json["groups"].as_array().unwrap();
    let group = |tier: &str, krate: &str| {
        groups
            .iter()
            .find(|g| g["tier"] == tier && g["crate"] == krate)
            .unwrap_or_else(|| panic!("no {tier} group for {krate}: {json}"))
    };
    let names = |group: &Value, status: &str| -> Vec<String> {
        group["entries"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, change)| change["status"] == status)
            .map(|(path, _)| path.clone())
            .collect()
    };

    let user = group("user", "shop");
    assert_eq!(names(user, "changed"), ["shop::Cart::add"]);
    assert!(names(user, "added").is_empty() && names(user, "removed").is_empty());

    let stock = group("crate", "stock");
    assert_eq!(names(stock, "added"), ["stock::restock"]);
    let mut changed = names(stock, "changed");
    changed.sort();
    assert_eq!(
        changed,
        ["stock::Code::Ok", "stock::DEF", "stock::FMT", "stock::Opts"]
    );

    let internal = group("internal", "shop");
    assert_eq!(names(internal, "added"), ["shop::cart::Cart::empty"]);
    assert_eq!(names(internal, "removed"), ["shop::cart::Cart::clear"]);

    // The changes to bodies, for example of `Cart::len`, are not interface
    // changes, so no other group changed.
    assert_eq!(groups.len(), 3, "{json}");

    let report = run(&dir, &["--base", "HEAD", "--tier", "internal"]);
    let expected = "### `shop::cart`\n\n```diff\n\
        \x20 impl Cart {\n\
        -     pub(super) fn clear(&mut self)\n\
        +     pub(super) fn empty(&mut self)\n\
        \x20 }\n\
        ```\n";
    assert!(report.contains(expected), "{report}");
}

/// Two runs on the same source give the same listing.
#[test]
fn lists_the_same_source_the_same_way() {
    let first = run(&fixture(), &["--format", "json"]);
    for _ in 0..3 {
        assert_eq!(run(&fixture(), &["--format", "json"]), first);
    }
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{} has no {from:?}", path.display());
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "target" || name == "Cargo.lock" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            copy_dir(&path, &to.join(&name));
        } else {
            fs::copy(&path, to.join(&name)).unwrap();
        }
    }
}
