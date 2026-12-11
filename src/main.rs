//! Lists the interfaces of a Rust workspace and shows how they change
//! between two revisions.

mod diff;
mod listing;
mod signature;
mod types;
mod workspace;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};

use crate::diff::Diff;
use crate::listing::{Listing, Tier};
use crate::signature::Sources;
use crate::workspace::{Build, Workspace};

/// The nightly toolchain that emits the rustdoc JSON format of the
/// `rustdoc-types` dependency. Change the two together.
const TOOLCHAIN: &str = "nightly-2026-10-15";

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// A directory of the workspace.
    #[arg(default_value = ".")]
    dir: PathBuf,

    /// Show the changes since this Git revision, instead of the listing of
    /// the working tree.
    #[arg(long)]
    base: Option<String>,

    /// Render the changes of an earlier `--format json` run, without a build.
    #[arg(long, conflicts_with = "base")]
    from: Option<PathBuf>,

    /// The package whose exports are the user interface.
    #[arg(long)]
    user_crate: Option<String>,

    /// Show only these tiers. Repeat for more than one.
    #[arg(long = "tier", value_enum)]
    tiers: Vec<Tier>,

    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,

    /// Show only this many unchanged entries around each change, instead of
    /// the whole interface of each tier and crate that changed. A `...` line
    /// replaces the entries that it leaves out. Only text and Markdown diffs
    /// use it: JSON always has all the entries.
    #[arg(long)]
    context: Option<usize>,

    /// The heading of a Markdown report.
    #[arg(long, default_value = "Interface changes")]
    title: String,

    /// Document the crates with all their features.
    #[arg(long)]
    all_features: bool,

    /// The toolchain that builds the rustdoc JSON.
    #[arg(long, default_value = TOOLCHAIN)]
    toolchain: String,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Markdown,
    Json,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let tiers = if args.tiers.is_empty() {
        vec![Tier::User, Tier::Crate, Tier::Internal]
    } else {
        args.tiers.clone()
    };
    let output = if let Some(from) = &args.from {
        let text =
            fs::read_to_string(from).with_context(|| format!("cannot read {}", from.display()))?;
        let diff: Diff = serde_json::from_str(&text)?;
        render_diff(diff, &args, &tiers)?
    } else {
        let workspace = Workspace::load(&args.dir)?;
        let build = Build {
            toolchain: args.toolchain.clone(),
            all_features: args.all_features,
        };
        let user_crate = args.user_crate.as_deref();
        let work = workspace.target_dir.join("overarcher");
        let head = list(&workspace, &build, &work.join("head"), user_crate)?;
        match &args.base {
            Some(base) => {
                let base_workspace = workspace.at_revision(base, &work.join("base-source"))?;
                let base = list(&base_workspace, &build, &work.join("base"), user_crate)?;
                render_diff(diff::diff(&base, &head), &args, &tiers)?
            }
            None => render_listing(head, &args, &tiers)?,
        }
    };
    std::io::stdout().write_all(output.as_bytes())?;
    Ok(())
}

fn list(
    workspace: &Workspace,
    build: &Build,
    target_dir: &Path,
    user_crate: Option<&str>,
) -> Result<Listing> {
    let docs = workspace.document(build, target_dir)?;
    if let Some(user_crate) = user_crate {
        ensure!(
            docs.iter().any(|doc| doc.package == user_crate),
            "{user_crate} is not a published library package of {}",
            workspace.root.display()
        );
    }
    let mut sources = Sources::new(&workspace.root);
    Ok(listing::list(&docs, user_crate, &mut sources))
}

fn render_diff(mut diff: Diff, args: &Args, tiers: &[Tier]) -> Result<String> {
    diff.retain_tiers(tiers);
    Ok(match args.format {
        Format::Text => diff.text(args.context),
        Format::Markdown => diff.markdown(&args.title, args.context),
        Format::Json => serde_json::to_string_pretty(&diff)? + "\n",
    })
}

fn render_listing(mut listing: Listing, args: &Args, tiers: &[Tier]) -> Result<String> {
    listing.retain(|(tier, _), _| tiers.contains(tier));
    Ok(match args.format {
        Format::Json => {
            let groups: Vec<_> = listing
                .iter()
                .map(|((tier, krate), entries)| {
                    serde_json::json!({ "tier": tier, "crate": krate, "entries": entries })
                })
                .collect();
            serde_json::to_string_pretty(&groups)? + "\n"
        }
        Format::Text | Format::Markdown => diff::listing_text(&listing),
    })
}
