//! Standalone exploration prototype. Assets are embedded; no server or CDN is needed.
use crate::model::{Level, Snapshot};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(serde::Serialize)]
pub struct SourceNavigation {
    pub endpoint: String,
    pub token: String,
}

#[derive(serde::Serialize)]
pub struct AnalysisStatus {
    pub mode: &'static str,
    pub label: String,
    pub complete: bool,
    pub summary: &'static str,
}

pub fn analysis_status(snapshot: &Snapshot) -> AnalysisStatus {
    let Some(metadata) = &snapshot.analysis else {
        return AnalysisStatus {
            mode: "syntax-only",
            label: "syntax-only".into(),
            complete: false,
            summary: "Partial syntax analysis.",
        };
    };
    // Completeness belongs to the original analysis, not the current projection.
    // Removing unresolved evidence from a view must never make it complete.
    let complete = metadata["complete"].as_bool() == Some(true);
    let backend = metadata["backend"].as_str().unwrap_or("semantic backend");
    let version = metadata["version"]
        .as_str()
        .map(|version| format!(" {version}"))
        .unwrap_or_default();
    AnalysisStatus {
        mode: "semantic",
        label: format!("semantic · {backend}{version}"),
        complete,
        summary: if complete {
            "Complete for the recorded configuration."
        } else {
            "Partial semantic analysis."
        },
    }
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
    // Identify source facts independently of the generated starting view and the
    // ephemeral source-navigation session. This is private to HTML view URLs.
    let snapshot_id = format!("{:x}", Sha256::digest(serde_json::to_vec(snapshot)?));
    let data = serde_json::to_string(&serde_json::json!({
        "snapshot": snapshot,
        "snapshot_id": snapshot_id,
        "analysis_status": analysis_status(snapshot),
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
        .replace("/* VIEW_URL */", include_str!("html_view_url.js"))
        .replace("/* EXPLORER */", include_str!("html_explorer.js"));
    let (before, after) = page.split_once("__SNAPSHOT__").unwrap();
    Ok(format!("{before}{data}{after}"))
}
