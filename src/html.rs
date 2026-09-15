//! Standalone exploration prototype. Assets are embedded; no server or CDN is needed.
use crate::model::{Level, Snapshot};
use std::path::Path;

pub fn print(
    snapshot: &Snapshot,
    level: &Level,
    exclude: &[String],
    kinds: Option<&[String]>,
    project: &str,
    source_root: &Path,
) -> Result<(), serde_json::Error> {
    let data = serde_json::to_string(&serde_json::json!({
        "snapshot": snapshot,
        "project": project,
        "source_root": source_root.display().to_string(),
        "source_path_style": if cfg!(windows) { "windows" } else { "unix" },
        "initial": {"scope": level.scope, "expanded": level.expanded, "patterns": exclude, "kinds": kinds, "context": level.context, "view_removed": level.view_removed},
    }))?
    // Project-controlled names and paths must never terminate the JSON script element.
    .replace('<', "\\u003c");
    let page = include_str!("html_explorer.html")
        .replace("/* MODEL */", include_str!("html_model.js"))
        .replace("/* EXPLORER */", include_str!("html_explorer.js"));
    let (before, after) = page.split_once("__SNAPSHOT__").unwrap();
    print!("{before}{data}{after}");
    Ok(())
}
