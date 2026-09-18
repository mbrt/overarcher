mod extract;
mod html;
mod model;
mod semantic;
mod serve;

use model::{Exclusions, Level, Snapshot};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::PathBuf,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("overarcher: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = PathBuf::from(".");
    let mut format = String::from("text");
    let mut explicit_format = false;
    let mut serve_mode = false;
    let mut semantic_mode = false;
    let mut semantic_options = semantic::Options::default();
    let mut scope = None;
    let mut expand = Vec::new();
    let mut exclude = Vec::new();
    let mut remove = Vec::new();
    let mut focus = None;
    let mut context_expand = Vec::new();
    let mut context_open = BTreeSet::new();
    let mut kinds = None;
    let mut details = false;
    let mut all = false;
    let mut input_set = false;
    let mut args = env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "overarcher [PROJECT | FILE.rs] [OPTIONS]\n\nDefault: the workspace's first level, with aggregate actual uses.\n\n  --expand BLOCK...               Open blocks, keeping siblings collapsed\n  --exclude PATTERN...            Exclude blocks, descendants, and connected uses\n  --level BLOCK                   Focus on a block's immediate children\n  --focus BLOCK                  Focus here after the starting level/expansion\n  --context incoming|outgoing|both  Reveal direct external neighbors\n  --context-expand BLOCK...       Open revealed neighbors without another hop\n  --remove BLOCK...               Remove boxes from view, retaining their uses\n  --kinds KIND...                 Show selected kinds; retain hidden kinds' uses\n  --format text|json|mermaid|html  Select output (default: text)\n  --serve                        Serve one local report; source clicks open editor + project\n  --semantic                     Resolve uses with pinned rust-analyzer libraries\n  --allow-build                  Allow build scripts and proc macros (with --semantic)\n  --all-features                 Enable all Cargo features (with --semantic)\n  --features A,B                 Enable named Cargo features (with --semantic)\n  --cfg FLAG                     Add a cfg flag; repeat for more (with --semantic)\n  --target TRIPLE                Analyze a Cargo target triple (with --semantic)\n  --cargo-target NAME,NAME        Select Cargo roots by name or ID; repeat for more\n  --details                      Include source evidence and coverage notes\n  --all                          Dump all remaining elements and observations\n\nBlocks accept exact IDs, package names, or unambiguous names/module paths.\nDeep expansion opens its ancestors too. --expand and --exclude can be repeated.\nExclusions match names, IDs, or module paths; * spans any characters and ? one.\nQuote wildcard patterns to keep your shell from expanding them.\nKinds: struct, enum, trait, type_alias, function, method, field; all resets, none keeps hierarchy.\nPackages, crates, modules, and ancestors of selected kinds remain navigable.\nSemantic analysis includes workspace targets and benchmarks, excluding integration tests\nand cfg(test) code. Coverage is complete only for its recorded configuration; gaps remain visible.\nBuild scripts and procedural macros require --allow-build.\nHTML embeds the complete snapshot; options set its initial, reversible view.\nOpen the generated file locally to remove boxes, reveal context, and inspect evidence.\n\nExamples:\n  cargo run -- ~/priv/glassdb-rs\n  cargo run -- ~/priv/glassdb-rs --exclude 'glassdb-bench-*'\n  cargo run -- ~/priv/glassdb-rs --expand glassdb-storage glassdb-trans\n  cargo run -- ~/priv/glassdb-rs --level glassdb_storage\n  cargo run -- ~/priv/glassdb-rs --format html > /tmp/glassdb.html\n  cargo run -- ~/priv/glassdb-rs --serve\n  cargo run -- ~/priv/glassdb-rs --semantic --allow-build --serve\n\nDefault: partial syntax-based observations. --semantic selects semantic resolution.\nNeither analysis establishes a purity verdict."
                );
                return Ok(());
            }
            "--context" => {
                let message = format!("{arg} needs incoming, outgoing, both, or none");
                let side = args.next().ok_or_else(|| message.clone())?;
                match side.as_str() {
                    "incoming" | "outgoing" => {
                        context_open.insert(side);
                    }
                    "both" => {
                        context_open.extend(["incoming".into(), "outgoing".into()]);
                    }
                    "none" => context_open.clear(),
                    _ => return Err(message.into()),
                }
            }
            "--focus" => {
                focus = Some(
                    args.next()
                        .ok_or("--focus needs a displayed block name or ID")?,
                )
            }
            "--level" => scope = Some(args.next().ok_or("--level needs a block name or ID")?),
            "--kinds" => {
                let mut selected = Vec::new();
                while args.peek().is_some_and(|a| !a.starts_with('-')) {
                    selected.push(args.next().unwrap());
                }
                if selected.is_empty() {
                    return Err("--kinds needs kind names, all, or none".into());
                }
                kinds = match selected.as_slice() {
                    [value] if value == "all" => None,
                    [value] if value == "none" => Some(Vec::new()),
                    _ => {
                        for kind in &selected {
                            if ![
                                "struct",
                                "enum",
                                "trait",
                                "type_alias",
                                "function",
                                "method",
                                "field",
                            ]
                            .contains(&kind.as_str())
                            {
                                return Err(format!("unknown kind {kind:?}; use struct, enum, trait, type_alias, function, method, field, all, or none").into());
                            }
                        }
                        selected.sort();
                        selected.dedup();
                        Some(selected)
                    }
                };
            }
            "--expand" | "--exclude" | "--context-expand" | "--remove" => {
                let values = if arg == "--expand" {
                    &mut expand
                } else if arg == "--exclude" {
                    &mut exclude
                } else if arg == "--remove" {
                    &mut remove
                } else {
                    &mut context_expand
                };
                let before = values.len();
                while args.peek().is_some_and(|a| !a.starts_with('-')) {
                    values.push(args.next().unwrap());
                }
                if before == values.len() {
                    return Err(format!("{arg} needs one or more names, IDs, or patterns").into());
                }
            }
            "--format" => {
                explicit_format = true;
                format = args
                    .next()
                    .ok_or("--format needs text, json, mermaid, or html")?
            }
            "--serve" => serve_mode = true,
            "--semantic" => semantic_mode = true,
            "--allow-build" => semantic_options.allow_build = true,
            "--all-features" => semantic_options.all_features = true,
            "--features" => semantic_options.features.extend(
                args.next()
                    .ok_or("--features needs comma-separated feature names")?
                    .split(',')
                    .map(str::to_owned),
            ),
            "--cargo-target" => semantic_options.cargo_targets.extend(
                args.next()
                    .ok_or("--cargo-target needs a target name or ID")?
                    .split(',')
                    .map(str::to_owned),
            ),
            "--cfg" => semantic_options
                .cfg
                .push(args.next().ok_or("--cfg needs a configuration flag")?),
            "--target" => {
                semantic_options.target = Some(args.next().ok_or("--target needs a target triple")?)
            }
            "--details" => details = true,
            "--all" => all = true,
            _ if !arg.starts_with('-') && !input_set => {
                input = arg.into();
                input_set = true;
            }
            _ => return Err(format!("unexpected argument {arg:?}; use --help").into()),
        }
    }
    if !["text", "json", "mermaid", "html"].contains(&format.as_str()) {
        return Err("format must be text, json, mermaid, or html".into());
    }
    if serve_mode {
        if explicit_format && format != "html" {
            return Err("--serve requires HTML; omit --format or use --format html".into());
        }
        format = "html".into();
    }
    if !context_expand.is_empty() && context_open.is_empty() {
        return Err("--context-expand requires an open --context".into());
    }
    if all && (focus.is_some() || !context_open.is_empty()) {
        return Err("--focus and --context select a view and cannot be combined with --all".into());
    }
    if all && !remove.is_empty() {
        return Err("--remove selects a view and cannot be combined with --all".into());
    }
    if all && kinds.is_some() {
        return Err(
            "--kinds selects displayed boxes; omit --all to request a selected view".into(),
        );
    }
    if all && format == "html" {
        return Err("HTML already embeds the full snapshot for exploration; omit --all".into());
    }
    if all && (scope.is_some() || !expand.is_empty()) {
        return Err("--all cannot be combined with --level or --expand".into());
    }
    let extract::Analysis {
        mut snapshot,
        source_root,
    } = if semantic_mode {
        semantic::analyze(&input, &semantic_options)
            .map_err(|error| format!("semantic analysis failed: {error:#}"))?
    } else {
        if semantic_options.allow_build
            || semantic_options.all_features
            || !semantic_options.features.is_empty()
            || !semantic_options.cargo_targets.is_empty()
            || !semantic_options.cfg.is_empty()
            || semantic_options.target.is_some()
        {
            return Err("semantic configuration options require --semantic".into());
        }
        extract::analyze(&input)?
    };
    let scope = scope
        .as_deref()
        .map(|s| snapshot.select(s, "workspace"))
        .transpose()?
        .unwrap_or_else(|| "workspace".into());
    // Capture full-snapshot context before reversible exclusions. Dormant roots
    // let clearing a filter restore direct neighbors without following another hop.
    let starting = snapshot
        .level_with_kinds(&scope, &expand, kinds.as_deref())
        .or_else(|error| {
            if format == "html" {
                snapshot.level(&scope, &expand)
            } else {
                Err(error)
            }
        })?;
    let focused = if let Some(selector) = &focus {
        let id = snapshot.select(selector, "workspace")?;
        if id != scope && !starting.nodes.contains(&id) {
            return Err(format!(
                "focus {id:?} is not displayed; use --level/--expand to show it first"
            )
            .into());
        }
        id
    } else {
        scope.clone()
    };
    let mut context = snapshot.capture_context(&focused, &starting);
    context.open = context_open;
    let mut final_expand: Vec<_> = starting
        .expanded
        .iter()
        .filter(|id| snapshot.contains(&focused, id))
        .cloned()
        .collect();
    final_expand.extend(context_expand);
    let mut view_removed: BTreeSet<_> = remove
        .iter()
        .map(|selector| snapshot.select(selector, "workspace"))
        .collect::<Result<_, _>>()?;
    if view_removed
        .iter()
        .any(|id| snapshot.contains(id, &focused))
    {
        return Err(
            "--remove cannot remove the focused scope or its ancestors; focus its parent first"
                .into(),
        );
    }
    let selected_removals = view_removed.clone();
    view_removed.retain(|id| {
        !selected_removals
            .iter()
            .any(|parent| parent != id && snapshot.contains(parent, id))
    });
    if format == "html" {
        // Validate selectors before view actions can hide their target boxes.
        let validated = snapshot.context_level(context.clone(), &final_expand, None)?;
        let level = if view_removed.is_empty() {
            validated
        } else {
            snapshot.context_level_with_removals(
                context,
                &validated.expanded.into_iter().collect::<Vec<_>>(),
                None,
                &view_removed,
            )?
        };
        let server = serve_mode
            .then(|| serve::Server::bind(&snapshot, &source_root))
            .transpose()?;
        let page = html::render(
            &snapshot,
            &level,
            &exclude,
            kinds.as_deref(),
            &input.display().to_string(),
            &source_root,
            server.as_ref().map(serve::Server::navigation),
        )?;
        if let Some(server) = server {
            server.run(page)?;
        } else {
            print!("{page}");
        }
        return Ok(());
    }
    let exclusions = if exclude.is_empty() {
        None
    } else {
        Some(snapshot.exclude(&exclude))
    };
    if !snapshot.elements.contains_key(&scope) || !snapshot.elements.contains_key(&focused) {
        return Err("selected level was excluded; choose another level or change --exclude".into());
    }
    // Keep ordinary CLI selector rejection when an initial expansion is excluded.
    snapshot.level_with_kinds(&scope, &expand, kinds.as_deref())?;
    let validated = snapshot.context_level(context.clone(), &final_expand, kinds.as_deref())?;
    let level = if view_removed.is_empty() {
        validated
    } else {
        snapshot.context_level_with_removals(
            context,
            &validated.expanded.into_iter().collect::<Vec<_>>(),
            kinds.as_deref(),
            &view_removed,
        )?
    };
    match format.as_str() {
        "json" => print_json(&snapshot, &level, all, details, exclusions.as_ref())?,
        "mermaid" => {
            print_mermaid(&snapshot, &level, all);
            if let Some(exclusions) = &exclusions {
                println!(
                    "  %% Filtered out {} elements and {} observations.",
                    exclusions.removed_elements, exclusions.removed_observations
                );
            }
        }
        _ => {
            print_text(&snapshot, &level, all, details);
            if let Some(exclusions) = &exclusions {
                println!(
                    "Excluded {} elements and {} observations ({} matched roots).",
                    exclusions.removed_elements,
                    exclusions.removed_observations,
                    exclusions.matched_roots.len()
                );
            }
        }
    }
    Ok(())
}

fn print_json(
    snapshot: &Snapshot,
    level: &Level,
    all: bool,
    details: bool,
    exclusions: Option<&Exclusions>,
) -> Result<(), serde_json::Error> {
    let analysis = html::analysis_status(snapshot);
    if all {
        let mut output = serde_json::json!({"schema":"overarcher-prototype-1","analysis":analysis.mode,"snapshot":snapshot});
        if let Some(exclusions) = exclusions {
            output["exclusions"] = serde_json::to_value(exclusions)?;
        }
        println!("{}", serde_json::to_string_pretty(&output)?);
        return Ok(());
    }
    let evidence_ids: BTreeSet<_> = level
        .links
        .iter()
        .flat_map(|l| l.evidence.iter())
        .chain(level.unresolved_uses.iter())
        .copied()
        .collect();
    let mut output = serde_json::json!({
        "schema":"overarcher-prototype-1", "analysis":analysis.mode,
        "scope":&snapshot.elements[&level.scope],
        "expanded":level.expanded,
        "view_removed":level.view_removed,
        "blocks":level.nodes.iter().map(|id| &snapshot.elements[id]).collect::<Vec<_>>(),
        "relationships":level.links.iter().map(|l|serde_json::json!({"from":l.from,"to":l.to,"kind":l.kind,"observations":l.evidence.len()})).collect::<Vec<_>>(),
        "coverage":{"internal_observations":level.hidden_uses.len(),"unresolved_observations":level.unresolved_uses.len(),"notes":snapshot.limitations.len(),"complete":analysis.complete},
    });
    if let Some(metadata) = &snapshot.analysis {
        output["analysis_metadata"] = metadata.clone();
    }
    if let Some(context) = &level.context {
        output["context"] = serde_json::to_value(context)?;
        output["roots"] = serde_json::to_value(&level.roots)?;
    }
    if let Some(exclusions) = exclusions {
        output["exclusions"] = serde_json::to_value(exclusions)?;
    }
    if let Some(kinds) = &level.kinds {
        output["kinds"] = serde_json::to_value(kinds)?;
    }
    if details {
        output["relationships"] = serde_json::to_value(&level.links)?;
        output["evidence"] = serde_json::to_value(
            evidence_ids
                .iter()
                .map(|&i| (i.to_string(), &snapshot.uses[i]))
                .collect::<BTreeMap<_, _>>(),
        )?;
        output["limitations"] = serde_json::to_value(&snapshot.limitations)?;
    }
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

fn print_text(snapshot: &Snapshot, level: &Level, all: bool, details: bool) {
    let analysis = html::analysis_status(snapshot);
    println!("Overarcher · {} · {}\n", analysis.label, level.scope);
    if let Some(kinds) = &level.kinds {
        println!(
            "Displayed kinds: {} (hierarchy retained; hidden kinds keep their uses).\n",
            if kinds.is_empty() {
                "none".into()
            } else {
                kinds.join(", ")
            }
        );
    }
    if let Some(context) = &level.context {
        for side in ["incoming", "outgoing"] {
            if level.roots.contains(&format!("@{side}")) {
                println!(
                    "{} context: {}",
                    if side == "incoming" {
                        "Incoming"
                    } else {
                        "Outgoing"
                    },
                    if context.open.contains(side) {
                        "open"
                    } else {
                        "collapsed"
                    }
                );
            }
        }
    }
    let allowed = snapshot.kind_elements(level.kinds.as_deref());
    if all {
        print_blocks(snapshot, level, "workspace", 0, true, &allowed);
        println!("\nObserved uses:");
        for usage in &snapshot.uses {
            print_use(usage);
        }
    } else {
        print_blocks(snapshot, level, &level.scope, 0, false, &allowed);
        println!("\nObserved relationships:");
        let mut pairs: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
        for link in &level.links {
            pairs
                .entry((&link.from, &link.to))
                .or_default()
                .push(format!("{} {}", link.evidence.len(), link.kind));
        }
        if pairs.is_empty() {
            println!("  No matched uses cross these blocks in this analysis.");
        }
        for ((from, to), counts) in pairs {
            println!(
                "  {} -> {}  ({})",
                label(from, level),
                label(to, level),
                counts.join(", ")
            );
        }
        if details {
            println!("\nSource evidence for this view:");
            let evidence: BTreeSet<_> = level
                .links
                .iter()
                .flat_map(|l| l.evidence.iter())
                .chain(level.unresolved_uses.iter())
                .collect();
            for &index in evidence {
                print_use(&snapshot.uses[index]);
            }
        }
        println!(
            "\n{} observations inside collapsed blocks; {} unresolved observations in this scope.",
            level.hidden_uses.len(),
            level.unresolved_uses.len()
        );
        println!(
            "Expand: --expand BLOCK   Focus: --focus BLOCK   Context: --context incoming|outgoing|both"
        );
    }
    println!(
        "{} {} coverage notes. Use --details for evidence and limitations.",
        analysis.summary,
        snapshot.limitations.len()
    );
    if let Some(metadata) = &snapshot.analysis {
        let targets = metadata["targets"].as_array();
        println!(
            "Snapshot: {} recorded Cargo targets; {} unresolved observations before view exclusions.",
            targets.map_or(0, Vec::len),
            metadata["unresolved_observations"].as_u64().unwrap_or(0)
        );
        if metadata["tests"] == false {
            println!("Integration tests and cfg(test) code excluded.");
        }
        if details || all {
            println!("Recorded configuration:");
            for entry in metadata["configuration"].as_array().into_iter().flatten() {
                if let Some(entry) = entry.as_str() {
                    println!("  - {entry}");
                }
            }
            for target in targets.into_iter().flatten() {
                println!(
                    "  - target {}: features {}; cfg {}",
                    target["id"].as_str().unwrap_or("unknown"),
                    target["features"],
                    target["cfg"]
                );
            }
        }
    }
    if details || all {
        for limitation in &snapshot.limitations {
            println!("  - {limitation}");
        }
    }
}

fn print_use(usage: &model::ActualUse) {
    println!(
        "  {} -> {} [{}] {}:{} ({})",
        usage.from,
        usage.to.as_deref().unwrap_or("?"),
        usage.kind,
        usage.source.file,
        usage.source.line,
        usage.spelling
    );
    if let Some(precision) = &usage.source_precision {
        let source = match precision.as_str() {
            "exact" => "exact source location",
            "macro_callsite" => "macro call site (expanded code)",
            precision => precision,
        };
        println!(
            "    Resolution: {}; source: {source}.",
            usage.resolution.replace('_', " ")
        );
    }
    if let Some(reason) = &usage.reason {
        println!("    {reason}");
    }
}

fn print_blocks(
    snapshot: &Snapshot,
    level: &Level,
    scope: &str,
    depth: usize,
    all: bool,
    allowed: &BTreeSet<String>,
) {
    let ids = if !all && depth == 0 {
        level.roots.clone()
    } else {
        snapshot
            .children(scope)
            .into_iter()
            .filter(|id| level.context.is_none() || !level.roots.contains(id))
            .collect()
    };
    for id in ids.into_iter().filter(|id| !id.starts_with('@')) {
        if !all && !level.nodes.contains(&id) {
            continue;
        }
        let node = &snapshot.elements[&id];
        let children = snapshot
            .children(&id)
            .iter()
            .filter(|id| {
                allowed.contains(*id) && (level.context.is_none() || !level.roots.contains(id))
            })
            .count();
        let state = if children == 0 {
            "".into()
        } else if all || level.expanded.contains(&id) {
            " · expanded".into()
        } else {
            format!(" · {children} children")
        };
        println!(
            "{}{} [{}{}]  {}",
            "  ".repeat(depth),
            node.name,
            node.kind,
            state,
            id
        );
        if all || level.expanded.contains(&id) {
            print_blocks(snapshot, level, &id, depth + 1, all, allowed);
        }
    }
}

fn label<'a>(id: &'a str, level: &Level) -> &'a str {
    if id == "@incoming" {
        return "Incoming context";
    }
    if id == "@outgoing" {
        return "Outgoing context";
    }
    if id == "@outside" {
        return "Surrounding context";
    }
    if id == "@self" {
        return "self";
    }
    id.strip_prefix(&format!("{}::", level.scope))
        .or_else(|| id.strip_prefix("package:"))
        .unwrap_or(id)
}

fn print_mermaid(snapshot: &Snapshot, level: &Level, all: bool) {
    let analysis = html::analysis_status(snapshot);
    println!(
        "flowchart LR\n  %% {}. {} No purity verdict.",
        analysis.label, analysis.summary
    );
    if let Some(metadata) = &snapshot.analysis {
        println!(
            "  %% Snapshot: {} recorded Cargo targets; {} unresolved observations before view exclusions; {} coverage notes.",
            metadata["targets"].as_array().map_or(0, Vec::len),
            metadata["unresolved_observations"].as_u64().unwrap_or(0),
            snapshot.limitations.len()
        );
    }
    let mut ids: BTreeSet<String> = if all {
        snapshot.elements.keys().cloned().collect()
    } else {
        level.nodes.iter().cloned().collect()
    };
    if !all {
        ids.extend(level.roots.iter().cloned());
        for link in &level.links {
            ids.extend([link.from.clone(), link.to.clone()]);
        }
    }
    let ids: Vec<_> = ids.into_iter().collect();
    let index = |id: &str| ids.iter().position(|x| x == id).unwrap();
    let text = |id: &str| {
        let name = snapshot
            .elements
            .get(id)
            .map(|n| format!("{} ({})", n.name, n.kind))
            .unwrap_or_else(|| label(id, level).into());
        name.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
    };
    fn draw(
        snapshot: &Snapshot,
        level: &Level,
        id: &str,
        ids: &[String],
        text: &dyn Fn(&str) -> String,
    ) {
        let index = ids.iter().position(|x| x == id).unwrap();
        if level.expanded.contains(id) {
            println!("  subgraph n{index}[\"{}\"]", text(id));
            for child in snapshot.children(id).into_iter().filter(|id| {
                level.nodes.contains(id) && (level.context.is_none() || !level.roots.contains(id))
            }) {
                draw(snapshot, level, &child, ids, text);
            }
            println!("  end");
        } else {
            println!("  n{index}[\"{}\"]", text(id));
        }
    }
    if all {
        for id in &ids {
            println!("  n{}[\"{}\"]", index(id), text(id));
        }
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
    } else {
        for id in level.roots.iter().filter(|id| level.nodes.contains(id)) {
            draw(snapshot, level, id, &ids, &text);
        }
        for id in ids.iter().filter(|id| id.starts_with('@')) {
            println!("  n{}[\"{}\"]", index(id), text(id));
        }
        let mut pairs: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for link in &level.links {
            *pairs.entry((&link.from, &link.to)).or_default() += link.evidence.len();
        }
        if !pairs.is_empty() {
            let mut counts: Vec<_> = pairs.values().copied().collect();
            counts.sort_unstable();
            let minimum = counts[0] as f64;
            let maximum = counts[counts.len() - 1] as f64;
            let median =
                (counts[(counts.len() - 1) / 2] as f64 + counts[counts.len() / 2] as f64) / 2.0;
            // A logarithmic scale keeps smaller relationships visible across large ranges.
            let width = |count: f64| {
                if minimum == maximum {
                    3.0
                } else {
                    1.5 + 4.5 * (count.ln() - minimum.ln()) / (maximum.ln() - minimum.ln())
                }
            };
            for (edge, ((from, to), count)) in pairs.iter().enumerate() {
                println!("  n{} --> n{}", index(from), index(to));
                println!(
                    "  linkStyle {edge} stroke-width:{:.2}px",
                    width(*count as f64)
                );
            }
            println!(
                "  subgraph use_legend[\"Actual uses · logarithmic width · per view\"]\n    direction LR"
            );
            for (sample, (name, count)) in [
                ("Minimum", minimum),
                ("Median", median),
                ("Maximum", maximum),
            ]
            .iter()
            .enumerate()
            {
                println!(
                    "    legend_{sample}_from[\"{name}: {count} uses\"] --> legend_{sample}_to[\" \"]"
                );
            }
            println!("  end\n  classDef legend_sample fill:transparent,stroke:transparent");
            for (sample, count) in [minimum, median, maximum].iter().enumerate() {
                println!("  class legend_{sample}_from,legend_{sample}_to legend_sample");
                println!(
                    "  linkStyle {} stroke-width:{:.2}px",
                    pairs.len() + sample,
                    width(*count)
                );
            }
        }
        println!(
            "  %% {} internal observations; {} unresolved observations at this scope.",
            level.hidden_uses.len(),
            level.unresolved_uses.len()
        );
    }
}
