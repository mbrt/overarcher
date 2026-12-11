//! Runs the tool on the fixture workspace in `tests/fixtures/shop`. The tests
//! need the nightly toolchain that the tool pins.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/shop")
}

fn run(dir: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(dir)
        .args(["--user-crate", "shop"])
        .args(args)
        .output()
        .expect("run overarcher");
    assert!(
        output.status.success(),
        "overarcher failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// The paths of each tier and crate of a JSON listing.
fn listing(dir: &Path) -> Vec<(String, String, Vec<String>)> {
    let json: Value = serde_json::from_str(&run(dir, &["--format", "json"])).unwrap();
    json.as_array()
        .unwrap()
        .iter()
        .map(|group| {
            let entries = group["entries"].as_object().unwrap();
            (
                group["tier"].as_str().unwrap().to_owned(),
                group["crate"].as_str().unwrap().to_owned(),
                entries.keys().cloned().collect(),
            )
        })
        .collect()
}

fn paths<'a>(groups: &'a [(String, String, Vec<String>)], tier: &str, krate: &str) -> &'a [String] {
    groups
        .iter()
        .find(|(t, c, _)| t == tier && c == krate)
        .map(|(_, _, paths)| paths.as_slice())
        .unwrap_or_default()
}

#[test]
fn sorts_items_into_tiers() {
    let groups = listing(&fixture());
    let user = paths(&groups, "user", "shop");
    // Re-exports of another crate are part of the user interface.
    assert!(
        user.contains(&"shop::StockItem::new".to_owned()),
        "{user:?}"
    );
    assert!(
        user.contains(&"shop::ledger::record".to_owned()),
        "{user:?}"
    );
    assert!(user.contains(&"shop::Cart::add".to_owned()), "{user:?}");

    let stock = paths(&groups, "crate", "stock");
    assert!(stock.contains(&"stock::Item::new".to_owned()), "{stock:?}");
    assert!(
        stock.contains(&"stock::Priced::price".to_owned()),
        "{stock:?}"
    );

    let internal = paths(&groups, "internal", "stock");
    assert!(
        internal.contains(&"stock::store::Item::cost".to_owned()),
        "{internal:?}"
    );
    assert!(
        internal.contains(&"stock::ledger::entry::size".to_owned()),
        "{internal:?}"
    );
    // A `pub` item that the root does not export is internal.
    assert!(
        internal.contains(&"stock::store::Shelf".to_owned()),
        "{internal:?}"
    );

    let internal = paths(&groups, "internal", "shop");
    assert!(
        internal.contains(&"shop::cart::Cart::clear".to_owned()),
        "{internal:?}"
    );

    let all: Vec<&String> = groups.iter().flat_map(|(_, _, paths)| paths).collect();
    assert!(
        !all.iter().any(|path| path.ends_with("private_helper")),
        "{all:?}"
    );
    assert!(!all.iter().any(|path| path.ends_with("secret")), "{all:?}");
    // A package with `publish = false` has no interface.
    assert!(
        !groups.iter().any(|(_, krate, _)| krate == "scripts"),
        "{groups:?}"
    );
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
    edit(
        &dir.join("stock/src/lib.rs"),
        "pub trait Priced",
        "pub fn restock() {}\n\npub trait Priced",
    );

    let json: Value =
        serde_json::from_str(&run(&dir, &["--base", "HEAD", "--format", "json"])).unwrap();
    let groups = json["groups"].as_array().unwrap();
    let group = |tier: &str, krate: &str| {
        groups
            .iter()
            .find(|g| g["tier"] == tier && g["crate"] == krate)
            .unwrap_or_else(|| panic!("no {tier} group for {krate}: {json}"))
    };
    let names = |group: &Value, kind: &str| -> Vec<String> {
        group[kind]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["path"].as_str().unwrap().to_owned())
            .collect()
    };

    let user = group("user", "shop");
    assert_eq!(names(user, "changed"), ["shop::Cart::add"]);
    assert!(names(user, "added").is_empty() && names(user, "removed").is_empty());

    let stock = group("crate", "stock");
    assert_eq!(names(stock, "added"), ["stock::restock"]);

    let internal = group("internal", "shop");
    assert_eq!(names(internal, "added"), ["shop::cart::Cart::empty"]);
    assert_eq!(names(internal, "removed"), ["shop::cart::Cart::clear"]);

    // The changes to bodies, for example of `Cart::len`, are not interface
    // changes, so no other group changed.
    assert_eq!(groups.len(), 3, "{json}");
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
