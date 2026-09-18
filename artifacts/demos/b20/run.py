#!/usr/bin/env python3
"""Render or serve a prepared B20 snapshot with the actual product modules."""

import argparse
import gzip
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def rust_string(path):
    text = str(path)
    hashes = "#"
    while '"' + hashes in text:
        hashes += "#"
    return f'r{hashes}"{text}"{hashes}'


def write_if_changed(path, content):
    if path.is_file() and path.read_bytes() == content:
        return
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as temporary:
        temporary.write(content)
        temporary_path = Path(temporary.name)
    temporary_path.replace(path)


def prepared_input(report, cache):
    with report.open("rb") as source:
        compressed = source.read(2) == b"\x1f\x8b"
    if not compressed:
        return report
    with report.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    destination = cache / f"snapshot-{digest}.json"
    if destination.is_file():
        return destination
    with tempfile.NamedTemporaryFile(dir=cache, delete=False) as temporary:
        temporary_path = Path(temporary.name)
        try:
            with gzip.open(report, "rb") as source:
                shutil.copyfileobj(source, temporary)
        except BaseException:
            temporary_path.unlink(missing_ok=True)
            raise
    temporary_path.replace(destination)
    return destination


def main():
    demo = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--implementation", type=Path, default=demo.parents[2],
                        help="Overarcher implementation checkout (default: this checkout)")
    parser.add_argument("--profile", choices=("native", "sim"), default="native",
                        help="prepared profile (default: native)")
    parser.add_argument("--project", type=Path, default=Path.home() / "priv/glassdb-rs",
                        help="GlassDB checkout used by source links")
    parser.add_argument("--report", type=Path,
                        help="override prepared input with a full JSON report, plain or gzip")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--serve", action="store_true",
                      help="serve locally with the product's source navigation")
    mode.add_argument("--output", type=Path,
                      help="write static HTML here (default: standard output)")
    args = parser.parse_args()
    implementation = args.implementation.expanduser().resolve()
    project = args.project.expanduser().resolve()
    report = (args.report or demo / f"{args.profile}.json.gz").expanduser().resolve()
    if not report.is_file():
        parser.error(f"prepared snapshot is missing: {report}; supply --report or regenerate it")
    if args.serve and not project.is_dir():
        parser.error(f"source-navigation project directory is missing: {project}")
    modules = {name.upper() + "_RS": implementation / "src" / f"{name}.rs"
               for name in ("model", "html", "serve")}
    for path in modules.values():
        if not path.is_file():
            parser.error(f"implementation module is missing: {path}")
    identity = hashlib.sha256(os.fsencode(implementation)).hexdigest()[:16]
    cache = Path(tempfile.gettempdir()) / "overarcher-b20-preview" / identity
    cache.mkdir(parents=True, exist_ok=True)
    source = (demo / "preview.rs").read_text()
    for placeholder, path in modules.items():
        source = source.replace(f"__{placeholder}__", rust_string(path))
    write_if_changed(cache / "preview.rs", source.encode())
    for name in ("Cargo.toml", "Cargo.lock"):
        write_if_changed(cache / name, (demo / name).read_bytes())
    prepared = prepared_input(report, cache)
    subprocess.run([
        "cargo", "build", "--quiet", "--offline", "--locked", "-j", "2",
        "--manifest-path", str(cache / "Cargo.toml"),
        "--target-dir", str(cache / "target"), "--bin", "b20-preview",
    ], cwd=cache, check=True)
    binary = cache / "target" / "debug" / ("b20-preview.exe" if os.name == "nt" else "b20-preview")
    command = [str(binary), "--report", str(prepared), "--project", str(project)]
    if args.serve:
        command.append("--serve")
    elif args.output:
        output = args.output.expanduser().resolve()
        output.parent.mkdir(parents=True, exist_ok=True)
        command.extend(("--output", str(output)))
    # Replace the helper so Ctrl-C/termination stop the actual server directly.
    os.execv(binary, command)


if __name__ == "__main__":
    try:
        main()
    except (OSError, subprocess.CalledProcessError, EOFError) as error:
        print(f"B20 preview: {error}", file=sys.stderr)
        sys.exit(1)
