//! Demo-only template: run.py substitutes paths to the actual implementation.
#![allow(dead_code)]

#[path = __HTML_RS__]
mod html;
#[path = __MODEL_RS__]
mod model;
#[path = __SERVE_RS__]
mod serve;

use model::{ActualUse, Element, Snapshot, Source};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{self, BufReader, Write},
    path::PathBuf,
};

fn text(value: &Value, key: &str) -> Result<String, String> {
    value[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("snapshot field {key:?} must be a string"))
}

fn optional_text(value: &Value, key: &str) -> Result<Option<String>, String> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("snapshot field {key:?} must be a string or null")),
    }
}

fn source(value: &Value) -> Result<Source, String> {
    let line = value["line"]
        .as_u64()
        .and_then(|line| usize::try_from(line).ok())
        .filter(|line| *line > 0)
        .ok_or_else(|| "snapshot source line must be a positive integer".to_string())?;
    Ok(Source {
        file: text(value, "file")?,
        line,
    })
}

fn snapshot(report: Value) -> Result<Snapshot, Box<dyn Error>> {
    let value = report
        .get("snapshot")
        .ok_or("expected a full report containing a snapshot object")?;
    let mut elements = BTreeMap::new();
    for (id, element) in value["elements"]
        .as_object()
        .ok_or("snapshot elements must be an object")?
    {
        let element_id = text(element, "id")?;
        if id != &element_id {
            return Err(format!("element key {id:?} differs from its stored ID").into());
        }
        elements.insert(
            id.clone(),
            Element {
                id: element_id,
                parent: optional_text(element, "parent")?,
                name: text(element, "name")?,
                kind: text(element, "kind")?,
                source: match element.get("source") {
                    None | Some(Value::Null) => None,
                    Some(value) => Some(source(value)?),
                },
            },
        );
    }
    let mut uses = Vec::new();
    for usage in value["uses"]
        .as_array()
        .ok_or("snapshot uses must be an array")?
    {
        uses.push(ActualUse {
            from: text(usage, "from")?,
            to: optional_text(usage, "to")?,
            kind: text(usage, "kind")?,
            spelling: text(usage, "spelling")?,
            member: optional_text(usage, "member")?,
            target_member: optional_text(usage, "target_member")?,
            source: source(&usage["source"])?,
            resolution: text(usage, "resolution")?,
            reason: optional_text(usage, "reason")?,
            source_precision: optional_text(usage, "source_precision")?,
        });
    }
    let limitations = value["limitations"]
        .as_array()
        .ok_or("snapshot limitations must be an array")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or("snapshot limitations must contain strings")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let snapshot = Snapshot {
        elements,
        uses,
        limitations,
        analysis: value
            .get("analysis")
            .filter(|value| !value.is_null())
            .cloned(),
    };
    // This helper must never silently discard fields from a prepared report.
    if serde_json::to_value(&snapshot)? != *value {
        return Err("prepared snapshot differs from the preview's model; use its matching implementation/helper".into());
    }
    Ok(snapshot)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut report_path = None;
    let mut project = None;
    let mut output = None;
    let mut should_serve = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--report" => {
                report_path = Some(PathBuf::from(args.next().ok_or("missing report path")?))
            }
            "--project" => {
                project = Some(PathBuf::from(args.next().ok_or("missing project path")?))
            }
            "--output" => output = Some(PathBuf::from(args.next().ok_or("missing output path")?)),
            "--serve" => should_serve = true,
            _ => return Err(format!("unknown preview argument {arg:?}").into()),
        }
    }
    if should_serve && output.is_some() {
        return Err("choose either --serve or --output".into());
    }
    let report_path = report_path.ok_or("--report is required")?;
    let project = project.ok_or("--project is required")?;
    let report = serde_json::from_reader(BufReader::new(fs::File::open(report_path)?))?;
    let snapshot = snapshot(report)?;
    let level = snapshot.level("workspace", &[])?;
    let server = should_serve
        .then(|| serve::Server::bind(&snapshot, &project))
        .transpose()?;
    let project_name = project
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("GlassDB");
    let page = html::render(
        &snapshot,
        &level,
        &[],
        None,
        project_name,
        &project,
        server.as_ref().map(serve::Server::navigation),
    )?;
    if let Some(server) = server {
        server.run(page)?;
    } else if let Some(output) = output {
        fs::write(output, page)?;
    } else {
        io::stdout().lock().write_all(page.as_bytes())?;
    }
    Ok(())
}
