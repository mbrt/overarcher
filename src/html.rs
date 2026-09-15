//! Standalone exploration prototype. Assets are embedded; no server or CDN is needed.
use crate::model::{Level, Snapshot};
use std::path::Path;

#[derive(serde::Serialize)]
pub struct SourceNavigation {
    pub endpoint: String,
    pub token: String,
}

pub fn render(
    snapshot: &Snapshot,
    level: &Level,
    exclude: &[String],
    kinds: Option<&[String]>,
    project: &str,
    source_root: &Path,
    source_navigation: Option<&SourceNavigation>,
) -> Result<String, serde_json::Error> {
    let data = serde_json::to_string(&serde_json::json!({
        "snapshot": snapshot,
        "project": project,
        "source_root": source_root.display().to_string(),
        "source_path_style": if cfg!(windows) { "windows" } else { "unix" },
        "source_navigation": source_navigation,
        "initial": {"scope": level.scope, "expanded": level.expanded, "patterns": exclude, "kinds": kinds, "context": level.context, "view_removed": level.view_removed},
    }))?
    // Project-controlled names and paths must never terminate the JSON script element.
    .replace('<', "\\u003c");
    let page = include_str!("html_explorer.html")
        .replace("/* MODEL */", include_str!("html_model.js"))
        .replace("/* EXPLORER */", include_str!("html_explorer.js"));
    let (before, after) = page.split_once("__SNAPSHOT__").unwrap();
    Ok(format!("{before}{data}{after}"))
}
