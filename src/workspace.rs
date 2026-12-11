//! Builds the rustdoc output of a Cargo workspace, for the working tree or
//! for a Git revision.

use std::fs::{self, File};
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::listing::CrateDoc;

/// The settings of a rustdoc build.
pub struct Build {
    /// The nightly toolchain that emits the rustdoc JSON format that this
    /// tool reads.
    pub toolchain: String,
    pub all_features: bool,
}

/// A Cargo workspace.
pub struct Workspace {
    pub root: PathBuf,
    pub target_dir: PathBuf,
    /// The package name and the target name of each library crate that the
    /// workspace publishes.
    libraries: Vec<(String, String)>,
}

#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    target_directory: PathBuf,
    packages: Vec<Package>,
    workspace_members: Vec<String>,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    publish: Option<Vec<String>>,
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
}

#[derive(Deserialize)]
struct FormatVersion {
    format_version: u32,
}

impl Workspace {
    /// The workspace that contains `dir`.
    pub fn load(dir: &Path) -> Result<Self> {
        let output = Command::new("cargo")
            .args(["metadata", "--no-deps", "--format-version", "1"])
            .current_dir(dir)
            .stderr(Stdio::inherit())
            .output()
            .context("cannot run cargo metadata")?;
        ensure!(
            output.status.success(),
            "cargo metadata failed in {}",
            dir.display()
        );
        let metadata: Metadata = serde_json::from_slice(&output.stdout)?;
        // A package with `publish = false` has an empty list of registries.
        // Such a package is a tool or an example, so it has no interface.
        let libraries = metadata
            .packages
            .iter()
            .filter(|package| metadata.workspace_members.contains(&package.id))
            .filter(|package| package.publish.as_ref().is_none_or(|r| !r.is_empty()))
            .filter_map(|package| {
                let target = package.targets.iter().find(|t| is_library(t))?;
                Some((package.name.clone(), target.name.clone()))
            })
            .collect();
        Ok(Workspace {
            root: metadata.workspace_root,
            target_dir: metadata.target_directory,
            libraries,
        })
    }

    /// The workspace of `revision`, extracted below `dir`. Files outside of
    /// the Git repository of the workspace are not part of it.
    pub fn at_revision(&self, revision: &str, dir: &Path) -> Result<Workspace> {
        let top = git(&self.root, &["rev-parse", "--show-toplevel"])?;
        let top = PathBuf::from(top.trim());
        let relative = self.root.strip_prefix(&top).unwrap_or(Path::new(""));
        let commit = git(
            &self.root,
            &["rev-parse", "--verify", &format!("{revision}^{{commit}}")],
        )
        .with_context(|| format!("unknown revision {revision}"))?;
        if dir.exists() {
            fs::remove_dir_all(dir)?;
        }
        fs::create_dir_all(dir)?;
        // `tar -m` gives each file the current time. Cargo treats an artifact
        // as fresh when it is newer than its sources, so older times could
        // reuse the artifacts of another revision.
        let mut archive = Command::new("git")
            .args(["archive", commit.trim()])
            .current_dir(&top)
            .stdout(Stdio::piped())
            .spawn()
            .context("cannot run git archive")?;
        let status = Command::new("tar")
            .args(["-x", "-m", "-C"])
            .arg(dir)
            .stdin(archive.stdout.take().expect("piped stdout"))
            .status()
            .context("cannot run tar")?;
        ensure!(
            archive.wait()?.success() && status.success(),
            "cannot extract {revision}"
        );
        Workspace::load(&dir.join(relative))
    }

    /// The rustdoc output of each library crate, with private items. Each
    /// revision needs its own `target_dir`: rustdoc writes the output of a
    /// crate to the same file for every revision, and Cargo does not write it
    /// again for a crate that it thinks is fresh.
    pub fn document(&self, build: &Build, target_dir: &Path) -> Result<Vec<CrateDoc>> {
        if self.libraries.is_empty() {
            return Ok(Vec::new());
        }
        let mut command = Command::new("cargo");
        command
            .arg(format!("+{}", build.toolchain))
            .args(["doc", "--no-deps", "--lib", "--quiet"])
            .arg("--target-dir")
            .arg(target_dir)
            .current_dir(&self.root)
            .env(
                "RUSTDOCFLAGS",
                "-Z unstable-options --output-format json --document-private-items --cap-lints allow",
            );
        for (library, _) in &self.libraries {
            command.args(["--package", library]);
        }
        if build.all_features {
            command.arg("--all-features");
        }
        // The warnings of the build are not about the interfaces, so they show
        // only when the build fails.
        let output = command.output().context("cannot run cargo doc")?;
        if !output.status.success() {
            std::io::stderr().write_all(&output.stderr)?;
            bail!("cargo doc failed in {}", self.root.display());
        }
        let mut docs = Vec::new();
        for (package, target) in &self.libraries {
            let path = target_dir
                .join("doc")
                .join(format!("{}.json", target.replace('-', "_")));
            docs.push(CrateDoc {
                package: package.clone(),
                doc: read_doc(&path)?,
            });
        }
        Ok(docs)
    }
}

fn is_library(target: &Target) -> bool {
    target
        .kind
        .iter()
        .any(|kind| matches!(kind.as_str(), "lib" | "rlib" | "proc-macro"))
}

fn read_doc(path: &Path) -> Result<rustdoc_types::Crate> {
    let open = || {
        File::open(path)
            .map(BufReader::new)
            .with_context(|| format!("cannot read {}", path.display()))
    };
    let version: FormatVersion = serde_json::from_reader(open()?)?;
    if version.format_version != rustdoc_types::FORMAT_VERSION {
        bail!(
            "{} has rustdoc JSON format {}, but this tool reads format {}; \
             use a toolchain that emits that format",
            path.display(),
            version.format_version,
            rustdoc_types::FORMAT_VERSION
        );
    }
    Ok(serde_json::from_reader(open()?)?)
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).current_dir(dir).output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?)
}
