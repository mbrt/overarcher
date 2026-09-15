#![cfg(unix)]

use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Shutdown, TcpStream},
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "overarcher-serve-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("bin")).unwrap();
        let fixture = Self(fs::canonicalize(root).unwrap());
        for executable in ["cargo", "rustc"] {
            let path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
                .map(|p| p.join(executable))
                .find(|p| p.is_file())
                .unwrap();
            symlink(path, fixture.0.join("bin").join(executable)).unwrap();
        }
        fixture.editor(
            "code",
            "printf '%s\\n' \"$@\" > \"$OVERARCHER_TEST_ARGS\"\n",
        );
        fixture.editor("zed", "printf '%s\\n' \"$@\" > \"$OVERARCHER_TEST_ARGS\"\n");
        fixture
    }

    fn write(&self, file: &str, text: impl AsRef<[u8]>) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn editor(&self, name: &str, body: &str) {
        let file = self.0.join("bin").join(name);
        fs::write(&file, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn standalone(&self) -> PathBuf {
        self.write(
            "project/entry.rs",
            "pub fn target() {}\npub fn uses() { target(); }\n",
        );
        self.0.join("project/entry.rs")
    }

    fn start(&self, input: &Path) -> Server {
        let mut child = Command::new(env!("CARGO_BIN_EXE_overarcher"))
            .arg(input)
            .arg("--serve")
            .env("PATH", self.0.join("bin"))
            .env("OVERARCHER_TEST_ARGS", self.0.join("args"))
            .env("OVERARCHER_TEST_PID", self.0.join("pid"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let mut server = Server {
            child,
            url: String::new(),
            host: String::new(),
            path: String::new(),
            payload: Value::Null,
        };
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(stdout).read_line(&mut line).unwrap();
            let _ = sender.send(line);
        });
        server.url = receiver
            .recv_timeout(Duration::from_secs(8))
            .expect("server prints and flushes URL promptly")
            .trim()
            .into();
        let (host, path) = server
            .url
            .strip_prefix("http://")
            .unwrap()
            .split_once('/')
            .unwrap();
        assert!(host.starts_with("127.0.0.1:"));
        server.host = host.into();
        server.path = format!("/{path}");
        let response = server.get();
        assert_eq!(response.status, 200, "{}", response.body);
        assert!(
            !response
                .headers
                .to_ascii_lowercase()
                .contains("access-control-allow-origin")
        );
        assert!(response.headers.contains("Cache-Control: no-store"));
        let payload = response
            .body
            .split_once("<script id=\"snapshot\" type=\"application/json\">")
            .unwrap()
            .1
            .split_once("</script>")
            .unwrap()
            .0;
        server.payload = serde_json::from_str(payload).unwrap();
        server
    }

    fn args(&self) -> Vec<String> {
        fs::read_to_string(self.0.join("args"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Server {
    child: Child,
    url: String,
    host: String,
    path: String,
    payload: Value,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Response {
    status: u16,
    headers: String,
    body: String,
}

impl Server {
    fn send(&self, raw: &str) -> Response {
        let mut stream = TcpStream::connect(&self.host).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(9)))
            .unwrap();
        stream.write_all(raw.as_bytes()).unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        read_response(stream)
    }

    fn get(&self) -> Response {
        self.send(&format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\n\r\n",
            self.path, self.host
        ))
    }

    fn post_text(&self, body: &str) -> String {
        format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nOrigin: http://{}\r\nX-Overarcher-Token: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            self.payload["source_navigation"]["endpoint"]
                .as_str()
                .unwrap(),
            self.host,
            self.host,
            self.payload["source_navigation"]["token"].as_str().unwrap(),
            body.len(),
            body,
        )
    }

    fn post(&self, body: Value) -> Response {
        self.send(&self.post_text(&body.to_string()))
    }

    fn use_index(&self, spelling: &str) -> usize {
        self.payload["snapshot"]["uses"]
            .as_array()
            .unwrap()
            .iter()
            .position(|u| u["spelling"] == spelling)
            .unwrap()
    }
}

fn read_response(stream: TcpStream) -> Response {
    let mut reader = BufReader::new(stream);
    let mut headers = String::new();
    loop {
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        if line == "\r\n" {
            break;
        }
        headers.push_str(&line);
    }
    let length = headers
        .lines()
        .find_map(|line| line.strip_prefix("Content-Length: "))
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    Response {
        status: headers.split_whitespace().nth(1).unwrap().parse().unwrap(),
        headers,
        body: String::from_utf8(body).unwrap(),
    }
}

#[test]
fn launches_editor_with_workspace_and_exact_recorded_locations() {
    let fixture = Fixture::new();
    let project = "project # ü;$(never-run)";
    fixture.write(
        &format!("{project}/Cargo.toml"),
        "[workspace]\nmembers = [\"member\"]\nresolver = \"2\"\n",
    );
    fixture.write(
        &format!("{project}/member/Cargo.toml"),
        "[package]\nname = \"source-links\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    let outside = fixture.0.join("external # ü;$(never-run).rs");
    fixture.write(
        "external # ü;$(never-run).rs",
        "pub fn uses() { crate::target(); }\n",
    );
    fixture.write(&format!("{project}/member/src/lib.rs"), format!("pub fn target() {{}}\npub fn uses() {{ target(); }}\n#[path = {:?}] pub mod external;\n", outside.to_str().unwrap()));
    let server = fixture.start(&fixture.0.join(project).join("member/Cargo.toml"));
    let root = fixture.0.join(project);
    assert_eq!(server.payload["source_root"], root.to_str().unwrap());
    for (editor, spelling, file, line) in [
        ("vscode", "target", root.join("member/src/lib.rs"), 2),
        ("zed", "crate::target", outside, 1),
    ] {
        let response = server.post(json!({"editor": editor, "use": server.use_index(spelling)}));
        assert_eq!(response.status, 200, "{}", response.body);
        assert_eq!(
            serde_json::from_str::<Value>(&response.body).unwrap(),
            json!({"ok":true})
        );
        let location = format!("{}:{line}:1", file.display());
        let root = root.display().to_string();
        assert_eq!(
            fixture.args(),
            if editor == "vscode" {
                vec![root, "--goto".into(), location]
            } else {
                vec!["--existing".into(), root, location]
            }
        );
    }
}

#[test]
fn rejects_cross_origin_unauthenticated_and_arbitrary_launch_requests() {
    let fixture = Fixture::new();
    let input = fixture.standalone();
    let server = fixture.start(&input);
    let body = json!({"editor":"vscode", "use":server.use_index("target")});
    let valid = server.post_text(&body.to_string());
    let token = server.payload["source_navigation"]["token"]
        .as_str()
        .unwrap();
    let origin = format!("Origin: http://{}\r\n", server.host);
    let host = format!("Host: {}\r\n", server.host);
    for request in [
        valid.replace(&origin, "Origin: https://example.com\r\n"),
        valid.replace(&origin, "Origin: null\r\n"),
        valid.replace(&origin, ""),
        valid.replace(token, "incorrect"),
        valid.replace(&format!("X-Overarcher-Token: {token}\r\n"), ""),
        valid.replace(&host, "Host: attacker.example\r\n"),
        valid.replace(
            &host,
            &format!(
                "Host: localhost:{}\r\n",
                server.host.split(':').nth(1).unwrap()
            ),
        ),
    ] {
        assert_eq!(server.send(&request).status, 403);
    }
    for name in ["Host", "Origin", "X-Overarcher-Token", "Content-Length"] {
        let line = valid
            .lines()
            .find(|line| line.starts_with(&format!("{name}:")))
            .unwrap();
        let duplicate = valid.replace("\r\n\r\n", &format!("\r\n{line}\r\n\r\n"));
        assert_eq!(server.send(&duplicate).status, 400);
    }
    for body in [
        json!({"editor":"sh", "use":0}),
        json!({"editor":"vscode", "use":999999}),
        json!({"editor":"vscode", "use":-1}),
        json!({"editor":"vscode", "use":"0"}),
        json!({"editor":"vscode", "use":0, "file":"/arbitrary.rs"}),
        json!({"editor":"vscode", "path":"/arbitrary.rs", "line":1}),
    ] {
        assert_eq!(server.post(body).status, 400);
    }
    assert_eq!(server.send(&valid.replacen("POST ", "GET ", 1)).status, 405);
    assert_eq!(
        server.send(&valid.replacen("POST ", "OPTIONS ", 1)).status,
        405
    );
    assert_eq!(
        server
            .send(&valid.replace("application/json", "text/plain"))
            .status,
        415
    );
    assert_eq!(server.send(&server.post_text("{invalid")).status, 400);
    assert!(
        !fixture.0.join("args").exists(),
        "rejected requests must not launch editors"
    );
    assert_eq!(server.post(body).status, 200);
    assert_eq!(
        fixture.args()[0],
        fixture.0.join("project").display().to_string()
    );
}

#[test]
fn rejects_oversized_or_incomplete_http_without_hanging_other_requests() {
    let fixture = Fixture::new();
    let server = fixture.start(&fixture.standalone());
    let body = json!({"editor":"vscode", "use":0}).to_string();
    let request = server.post_text(&body);
    let large = request.replace(
        &format!("Content-Length: {}", body.len()),
        "Content-Length: 999999999",
    );
    assert_eq!(server.send(&large).status, 413);
    let huge_header = request.replace(
        "Content-Type: application/json",
        &format!(
            "X-Large: {}\r\nContent-Type: application/json",
            "x".repeat(17_000)
        ),
    );
    assert_eq!(server.send(&huge_header).status, 413);
    let transfer = request.replace("\r\n\r\n", "\r\nTransfer-Encoding: chunked\r\n\r\n");
    assert_eq!(server.send(&transfer).status, 400);
    let no_length = request.replace(&format!("Content-Length: {}\r\n", body.len()), "");
    assert_eq!(server.send(&no_length).status, 411);
    let mut slow = TcpStream::connect(&server.host).unwrap();
    slow.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    slow.write_all(b"GET / HTTP/1.1\r\nHost:").unwrap();
    let start = Instant::now();
    assert_eq!(server.get().status, 200);
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "idle connection must not block page requests"
    );
    assert_eq!(read_response(slow).status, 408);
    assert!(start.elapsed() < Duration::from_secs(4));
    assert!(!fixture.0.join("args").exists());
}

#[test]
fn reports_missing_editor_nonzero_exit_and_removed_source() {
    let fixture = Fixture::new();
    let input = fixture.standalone();
    fixture.editor(
        "code",
        "printf 'intentional launch failure\\n' >&2\nexit 7\n",
    );
    fs::remove_file(fixture.0.join("bin/zed")).unwrap();
    let server = fixture.start(&input);
    let response = server.post(json!({"editor":"vscode", "use":0}));
    assert_eq!(response.status, 502);
    assert!(response.body.contains("VS Code") && response.body.contains("7"));
    let response = server.post(json!({"editor":"zed", "use":0}));
    assert_eq!(response.status, 502);
    assert!(response.body.contains("Could not start Zed") && response.body.contains("PATH"));
    fs::remove_file(input).unwrap();
    let response = server.post(json!({"editor":"vscode", "use":0}));
    assert_eq!(response.status, 422);
    assert!(response.body.contains("no longer available"));
}

#[test]
fn times_out_and_reaps_a_stuck_editor_command() {
    let fixture = Fixture::new();
    fixture.editor(
        "code",
        "printf '%s\\n' \"$$\" > \"$OVERARCHER_TEST_PID\"\nexec /bin/sleep 30\n",
    );
    let server = fixture.start(&fixture.standalone());
    let start = Instant::now();
    let response = server.post(json!({"editor":"vscode", "use":0}));
    assert_eq!(response.status, 504, "{}", response.body);
    assert!(response.body.contains("5 seconds"));
    assert!(start.elapsed() < Duration::from_secs(8));
    #[cfg(target_os = "linux")]
    {
        let pid = fs::read_to_string(fixture.0.join("pid")).unwrap();
        assert!(
            !Path::new("/proc").join(pid.trim()).exists(),
            "editor process was killed and reaped"
        );
    }
    assert_eq!(server.get().status, 200);
}

#[test]
fn serve_implies_html_and_rejects_conflicting_output_modes() {
    let fixture = Fixture::new();
    let input = fixture.standalone();
    for options in [
        vec!["--format", "text"],
        vec!["--format", "json"],
        vec!["--format", "mermaid"],
        vec!["--all"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_overarcher"))
            .arg(&input)
            .arg("--serve")
            .args(options)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
    let html = Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(input)
        .args(["--format", "html"])
        .output()
        .unwrap();
    assert!(html.status.success());
    let text = String::from_utf8(html.stdout).unwrap();
    assert!(text.contains("\"source_navigation\":null"));
    assert!(!text.contains("\"endpoint\":"));
    let first = fixture.start(&fixture.0.join("project/entry.rs"));
    let second = fixture.start(&fixture.0.join("project/entry.rs"));
    assert_ne!(first.path, second.path);
    let token = first.payload["source_navigation"]["token"]
        .as_str()
        .unwrap();
    assert_eq!(token.len(), 64);
    assert_ne!(
        first.payload["source_navigation"]["token"],
        second.payload["source_navigation"]["token"]
    );
    assert!(
        !first.path.contains(token),
        "URL and POST secret are independent"
    );
}
