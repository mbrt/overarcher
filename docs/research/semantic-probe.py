#!/usr/bin/env python3
"""Read-only rust-analyzer LSP probes; writes logs only to the supplied output dir.

This is research equipment, not an Overarcher extraction backend. No project
build scripts, procedural macros, cargo checks, or network fetches are enabled.
"""

import argparse
import json
import os
from pathlib import Path
import queue
import subprocess
import threading
import time


CASES = [
    ("receiver", "glassdb-storage/src/structlog.rs", "self.collection.physical_prefix()", "physical_prefix", "definition"),
    ("field", "glassdb-storage/src/structlog.rs", "TxId::from_bytes(raw.participant_id)", "participant_id", "definition"),
    ("inherent_self", "glassdb-storage/src/structlog.rs", "self.to_proto().encode_to_vec()", "to_proto", "definition"),
    ("derived_method", "glassdb-storage/src/structlog.rs", "pb::StructuralLog::decode(buf)", "decode", "definition"),
    ("dynamic_trait_call", "glassdb-backend/src/middleware/logger.rs", "self.inner.read(path).await", "read", "definition"),
    ("trait_impl_header", "glassdb-backend/src/middleware/logger.rs", "impl Backend for BackendLogger", "Backend", "definition"),
    ("trait_impl_body", "glassdb-data/src/paths.rs", "impl AsRef<str> for DbRoot {\n    fn as_ref(&self) -> &str {\n        self.as_str()", "as_str", "definition"),
    ("generic_parameter", "glassdb-concurr/src/shard.rs", "pub fn for_key(&self, key: &[u8]) -> &T", "T", "definition"),
    ("generic_field", "glassdb-concurr/src/shard.rs", "&self.shards[index(key, self.shards.len())]", "shards", "definition"),
    ("private_glob", "glassdb-storage/src/structlog.rs", "fn record_round_trips() {\n        let record = StructuralLog {", "StructuralLog", "definition"),
    ("public_glob", "glassdb-storage/src/structlog.rs", "fn to_proto(&self) -> pb::StructuralLog", "StructuralLog", "definition"),
    ("cfg_glob", "glassdb-concurr/src/shard.rs", "rt::available_parallelism()", "available_parallelism", "definition"),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--cases", type=Path, help="JSON array of [id, path, unique snippet, token, LSP operation]")
    args = parser.parse_args()
    root = args.project.resolve()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    cases = json.loads(args.cases.read_text()) if args.cases else [
        (name, "crates/" + path, snippet, token, method)
        for name, path, snippet, token, method in CASES
    ]
    config = {
        "cargo": {
            "buildScripts": {"enable": False, "rebuildOnSave": False},
            "allTargets": True,
            "features": [],
            "noDefaultFeatures": False,
            "extraArgs": ["--offline", "--locked"],
            "targetDir": str(out / "target"),
        },
        "procMacro": {"enable": False},
        "checkOnSave": False,
        "diagnostics": {"enable": False},
        "cachePriming": {"enable": False},
        "cfg": {"setTest": True},
        "numThreads": 2,
        "linkedProjects": [str(root / "Cargo.toml")],
    }
    messages = queue.Queue()
    log = (out / "server.stderr.log").open("w")
    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(out / "target"), RA_LOG="rust_analyzer=info")
    process = subprocess.Popen(["rust-analyzer"], cwd=root, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log)
    transcript = []
    sequence = 0
    quiescent = False

    def send(message):
        raw = json.dumps(dict(jsonrpc="2.0", **message)).encode()
        process.stdin.write(f"Content-Length: {len(raw)}\r\n\r\n".encode() + raw)
        process.stdin.flush()

    def read():
        while True:
            headers = {}
            while (line := process.stdout.readline()) not in (b"\r\n", b"\n", b""):
                key, value = line.decode().split(":", 1)
                headers[key.lower()] = value.strip()
            if not line:
                messages.put(None)
                return
            messages.put(json.loads(process.stdout.read(int(headers["content-length"]))))

    def next_message(deadline):
        nonlocal quiescent
        message = messages.get(timeout=max(0.01, deadline - time.monotonic()))
        if message is None:
            raise RuntimeError("rust-analyzer exited")
        if "method" in message:
            transcript.append(message)
            if message["method"] == "experimental/serverStatus":
                quiescent = message["params"].get("quiescent", False)
            if "id" in message:
                result = [config for _ in message["params"]["items"]] if message["method"] == "workspace/configuration" else None
                send({"id": message["id"], "result": result})
        return message

    def request(method, params):
        nonlocal sequence
        sequence += 1
        send({"id": sequence, "method": method, "params": params})
        deadline = time.monotonic() + 180
        while time.monotonic() < deadline:
            response = next_message(deadline)
            if response.get("id") == sequence and "method" not in response:
                return response
        raise TimeoutError(method)

    threading.Thread(target=read, daemon=True).start()
    results = {"config": config, "version": subprocess.check_output(["rust-analyzer", "--version"], text=True).strip(), "cases": []}
    start = time.monotonic()
    try:
        results["initialize"] = request("initialize", {
            "processId": os.getpid(), "rootUri": root.as_uri(),
            "capabilities": {"experimental": {"serverStatusNotification": True}},
            "initializationOptions": config,
            "workspaceFolders": [{"uri": root.as_uri(), "name": root.name}],
        })
        send({"method": "initialized", "params": {}})
        deadline = time.monotonic() + 180
        while not quiescent and time.monotonic() < deadline:
            next_message(deadline)
        if not quiescent:
            raise TimeoutError("workspace loading")
        results["load_seconds"] = round(time.monotonic() - start, 3)
        results["status"] = request("rust-analyzer/analyzerStatus", {})
        for name, path, snippet, token, operation in cases:
            file = root / path
            source = file.read_text()
            if source.count(snippet) != 1:
                raise ValueError(f"{name}: expected one occurrence of {snippet!r}, got {source.count(snippet)}")
            index = source.index(snippet) + snippet.index(token)
            prefix = source[:index]
            position = {"line": prefix.count("\n"), "character": len(prefix.rsplit("\n", 1)[-1].encode("utf-16-le")) // 2}
            response = request("textDocument/" + operation, {"textDocument": {"uri": file.as_uri()}, "position": position})
            results["cases"].append({"name": name, "file": path, "snippet": snippet, "token": token, "position": position, "operation": operation, "response": response})
            print(name, json.dumps(response.get("result", response.get("error"))), flush=True)
        results["elapsed_seconds"] = round(time.monotonic() - start, 3)
        request("shutdown", None)
        send({"method": "exit", "params": None})
        process.wait(timeout=10)
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait(timeout=10)
        log.close()
        (out / "results.json").write_text(json.dumps(results, indent=2) + "\n")
        (out / "notifications.json").write_text(json.dumps(transcript, indent=2) + "\n")


if __name__ == "__main__":
    main()
