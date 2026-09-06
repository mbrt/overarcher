mod extract;
mod model;

use model::{Level, Snapshot};
use std::{collections::BTreeSet, env, path::PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("overarcher: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = PathBuf::from(".");
    let mut format = String::from("text");
    let mut scope = None;
    let mut input_set = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "overarcher [PROJECT | FILE.rs] [--level ID] [--format text|json|mermaid]\n\nPrototype: inspect source hierarchy and syntactic actual uses.\nDefault input: current Cargo project. Default output: hierarchy and observed uses.\nWith --level, show immediate children and projected uses.\nExample: cargo run -- fixtures/catalog --level catalog:lib:catalog\nNo compiler resolution, purity score, or visibility-based findings."
                );
                return Ok(());
            }
            "--level" => scope = Some(args.next().ok_or("--level needs an element ID")?),
            "--format" => format = args.next().ok_or("--format needs text, json, or mermaid")?,
            _ if !arg.starts_with('-') && !input_set => {
                input = arg.into();
                input_set = true;
            }
            _ => return Err(format!("unexpected argument {arg:?}; use --help").into()),
        }
    }
    if !["text", "json", "mermaid"].contains(&format.as_str()) {
        return Err("format must be text, json, or mermaid".into());
    }
    let snapshot = extract::analyze(&input)?;
    let level = scope.as_deref().map(|s| snapshot.level(s)).transpose()?;
    match format.as_str() {
        "json" => println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "schema": "overarcher-prototype-0", "analysis": "syntax-only", "snapshot": snapshot, "level": level
            }))?
        ),
        "mermaid" => print_mermaid(&snapshot, level.as_ref()),
        _ => print_text(&snapshot, level.as_ref()),
    }
    Ok(())
}

fn print_text(snapshot: &Snapshot, level: Option<&Level>) {
    println!("Overarcher prototype · syntax-only · actual uses, not accessibility\n");
    if let Some(level) = level {
        println!("Level: {}", level.scope);
        for id in &level.children {
            let node = &snapshot.elements[id];
            println!("  {} [{}]  {}", node.name, node.kind, node.id);
        }
        println!("\nObserved relationships:");
        for link in &level.links {
            println!(
                "  {} -> {} [{}; {} observations]",
                link.from,
                link.to,
                link.kind,
                link.evidence.len()
            );
            for &index in &link.evidence {
                let usage = &snapshot.uses[index];
                println!(
                    "    {}:{}  {}",
                    usage.source.file, usage.source.line, usage.spelling
                );
            }
        }
        println!(
            "  {} uses inside collapsed elements; {} unresolved uses at this scope.",
            level.hidden_uses.len(),
            level.unresolved_uses.len()
        );
    } else {
        print_tree(snapshot, "workspace", 0);
        println!("\nObserved uses (syntactic matches need semantic verification):");
        for usage in &snapshot.uses {
            println!(
                "  {} -> {} [{}] {}:{} ({})",
                usage.from,
                usage.to.as_deref().unwrap_or("?"),
                usage.kind,
                usage.source.file,
                usage.source.line,
                usage.spelling
            );
        }
    }
    println!("\nCoverage / limitations:");
    for limitation in &snapshot.limitations {
        println!("  - {limitation}");
    }
}

fn print_tree(snapshot: &Snapshot, id: &str, depth: usize) {
    let node = &snapshot.elements[id];
    println!(
        "{}{} [{}]  {}",
        "  ".repeat(depth),
        node.name,
        node.kind,
        node.id
    );
    for child in snapshot
        .elements
        .values()
        .filter(|n| n.parent.as_deref() == Some(id))
    {
        print_tree(snapshot, &child.id, depth + 1);
    }
}

fn print_mermaid(snapshot: &Snapshot, level: Option<&Level>) {
    println!(
        "flowchart LR\n  %% Syntax-only prototype; no purity verdict. Unknown uses are retained in JSON/text."
    );
    let mut ids: BTreeSet<String> = match level {
        Some(level) => level.children.iter().cloned().collect(),
        None => snapshot.elements.keys().cloned().collect(),
    };
    if let Some(level) = level {
        for link in &level.links {
            ids.extend([link.from.clone(), link.to.clone()]);
        }
    }
    let ids: Vec<_> = ids.into_iter().collect();
    for (index, id) in ids.iter().enumerate() {
        let label = snapshot
            .elements
            .get(id)
            .map(|n| format!("{} ({})", n.name, n.kind))
            .unwrap_or_else(|| id.clone());
        println!(
            "  n{index}[\"{}\"]",
            label
                .replace('&', "&amp;")
                .replace('"', "&quot;")
                .replace('<', "&lt;")
        );
    }
    let index = |id: &str| ids.iter().position(|x| x == id).unwrap();
    if let Some(level) = level {
        for link in &level.links {
            println!(
                "  n{} -->|{}: {}| n{}",
                index(&link.from),
                link.kind,
                link.evidence.len(),
                index(&link.to)
            );
        }
        println!(
            "  %% {} uses within collapsed elements; {} unresolved uses at this scope.",
            level.hidden_uses.len(),
            level.unresolved_uses.len()
        );
    } else {
        for node in snapshot.elements.values() {
            if let Some(parent) = &node.parent {
                println!("  n{} -. contains .-> n{}", index(parent), index(&node.id));
            }
        }
        for usage in &snapshot.uses {
            if let Some(target) = &usage.to {
                println!(
                    "  n{} -->|{}| n{}",
                    index(&usage.from),
                    usage.kind,
                    index(target)
                );
            }
        }
    }
}
