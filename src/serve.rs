//! One local snapshot, with authenticated source actions for fixed editor CLIs.
use crate::{
    html::SourceNavigation,
    model::{Snapshot, Source},
};
use serde::Deserialize;
use std::{
    error::Error,
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const MAX_HEADERS: usize = 16 * 1024;
const MAX_BODY: usize = 4096;
const MAX_CONNECTIONS: usize = 8;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(5);

pub struct Server {
    listener: TcpListener,
    host: String,
    page_path: String,
    navigation: SourceNavigation,
    root: PathBuf,
    sources: Vec<Source>,
}

struct State {
    host: String,
    origin: String,
    page_path: String,
    navigation: SourceNavigation,
    page: String,
    root: PathBuf,
    sources: Vec<Source>,
}

impl Server {
    pub fn bind(snapshot: &Snapshot, root: &Path) -> Result<Self, Box<dyn Error>> {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
        let host = listener.local_addr()?.to_string();
        let page_path = format!("/{}/", random_token()?);
        Ok(Self {
            listener,
            host,
            navigation: SourceNavigation {
                endpoint: format!("{page_path}open-source"),
                token: random_token()?,
            },
            page_path,
            root: root.to_owned(),
            sources: snapshot.uses.iter().map(|u| u.source.clone()).collect(),
        })
    }

    pub fn navigation(&self) -> &SourceNavigation {
        &self.navigation
    }

    pub fn run(self, page: String) -> io::Result<()> {
        let state = Arc::new(State {
            origin: format!("http://{}", self.host),
            host: self.host,
            page_path: self.page_path,
            navigation: self.navigation,
            page,
            root: self.root,
            sources: self.sources,
        });
        println!("{}{}", state.origin, state.page_path);
        io::stdout().flush()?;
        eprintln!("Serving one snapshot. Keep this command running; press Ctrl-C to stop.");
        let connections = Arc::new(AtomicUsize::new(0));
        for stream in self.listener.incoming() {
            let mut stream = stream?;
            // Drop excess connections without allocating an unbounded thread pool.
            if connections.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
                continue;
            }
            connections.fetch_add(1, Ordering::Relaxed);
            let active = ActiveConnection(Arc::clone(&connections));
            let state = Arc::clone(&state);
            thread::Builder::new()
                .name("source-navigation".into())
                .spawn(move || {
                    let _active = active;
                    let _ = stream.set_write_timeout(Some(REQUEST_TIMEOUT));
                    if let Err(error) = handle(&mut stream, &state) {
                        let _ = respond_error(&mut stream, error);
                    }
                })?;
        }
        Ok(())
    }
}

struct ActiveConnection(Arc<AtomicUsize>);

impl Drop for ActiveConnection {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

fn random_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, Vec<u8>)>,
    body: Vec<u8>,
}

type HttpError = (u16, String);

impl Request {
    fn header(&self, name: &str) -> Result<Option<&str>, HttpError> {
        let mut values = self
            .headers
            .iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case(name));
        let value = values.next();
        if values.next().is_some() {
            return Err((400, format!("Duplicate {name} header.")));
        }
        value
            .map(|(_, value)| {
                std::str::from_utf8(value).map_err(|_| (400, format!("Invalid {name} header.")))
            })
            .transpose()
    }
}

fn read_request(stream: &mut TcpStream) -> Result<Request, HttpError> {
    let deadline = Instant::now() + REQUEST_TIMEOUT;
    let mut bytes = Vec::new();
    let (mut request, body_start) = loop {
        let mut headers = [httparse::EMPTY_HEADER; 32];
        let mut parsed = httparse::Request::new(&mut headers);
        match parsed.parse(&bytes) {
            Ok(httparse::Status::Complete(size)) => {
                if size > MAX_HEADERS {
                    return Err((413, "Request headers are too large.".into()));
                }
                break (
                    Request {
                        method: parsed.method.unwrap().into(),
                        path: parsed.path.unwrap().into(),
                        headers: parsed
                            .headers
                            .iter()
                            .map(|h| (h.name.into(), h.value.to_vec()))
                            .collect(),
                        body: Vec::new(),
                    },
                    size,
                );
            }
            Ok(httparse::Status::Partial) if bytes.len() < MAX_HEADERS => {}
            Ok(_) => return Err((413, "Request headers are too large.".into())),
            Err(_) => return Err((400, "Malformed HTTP request.".into())),
        }
        read_more(stream, &mut bytes, deadline)?;
    };
    if request.header("transfer-encoding")?.is_some() {
        return Err((400, "Transfer-Encoding is not supported.".into()));
    }
    let length = match request.header("content-length")? {
        Some(value) if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => value
            .parse::<usize>()
            .map_err(|_| (413, "Request body is too large.".into()))?,
        Some(_) => return Err((400, "Invalid Content-Length.".into())),
        None if request.method == "POST" => {
            return Err((411, "Content-Length is required.".into()));
        }
        None => 0,
    };
    if length > MAX_BODY {
        return Err((413, "Request body is too large.".into()));
    }
    while bytes.len() - body_start < length {
        read_more(stream, &mut bytes, deadline)?;
    }
    // Each connection handles exactly one request; pipelining is not supported.
    request.body = bytes[body_start..body_start + length].to_vec();
    Ok(request)
}

fn read_more(
    stream: &mut TcpStream,
    bytes: &mut Vec<u8>,
    deadline: Instant,
) -> Result<(), HttpError> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| (408, "Request timed out.".into()))?;
    stream
        .set_read_timeout(Some(remaining))
        .map_err(|e| (400, e.to_string()))?;
    let mut buffer = [0u8; 2048];
    match stream.read(&mut buffer) {
        Ok(0) => Err((400, "Incomplete HTTP request.".into())),
        Ok(n) => {
            bytes.extend_from_slice(&buffer[..n]);
            Ok(())
        }
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ) =>
        {
            Err((408, "Request timed out.".into()))
        }
        Err(e) => Err((400, format!("Could not read request: {e}"))),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenSource {
    editor: String,
    #[serde(rename = "use")]
    use_index: usize,
}

fn handle(stream: &mut TcpStream, state: &State) -> Result<(), HttpError> {
    let request = read_request(stream)?;
    if request.header("host")? != Some(state.host.as_str()) {
        return Err((403, "This request did not address the local report.".into()));
    }
    if request.path == state.page_path && request.method == "GET" {
        return respond(stream, 200, "text/html; charset=utf-8", &state.page)
            .map_err(|e| (500, e.to_string()));
    }
    if request.path != state.navigation.endpoint {
        return Err((404, "This report URL was not found.".into()));
    }
    if request.method != "POST" {
        return Err((405, "Source navigation requires POST.".into()));
    }
    if request.header("origin")? != Some(state.origin.as_str())
        || request.header("x-overarcher-token")? != Some(state.navigation.token.as_str())
    {
        return Err((403, "Open source from this local report's own page.".into()));
    }
    if !request.header("content-type")?.is_some_and(|value| {
        value
            .split(';')
            .next()
            .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"))
    }) {
        return Err((415, "Source navigation requires application/json.".into()));
    }
    let open: OpenSource = serde_json::from_slice(&request.body)
        .map_err(|_| (400, "Expected an editor and a snapshot use index.".into()))?;
    let source = state
        .sources
        .get(open.use_index)
        .ok_or_else(|| (400, "This use is not in the report's snapshot.".into()))?;
    launch(&open.editor, &state.root, source)?;
    respond(stream, 200, "application/json", r#"{"ok":true}"#).map_err(|e| (500, e.to_string()))
}

fn launch(editor: &str, root: &Path, source: &Source) -> Result<(), HttpError> {
    let (executable, name) = match editor {
        "zed" => ("zed", "Zed"),
        "vscode" => ("code", "VS Code"),
        _ => return Err((400, "Choose Zed or VS Code.".into())),
    };
    let file = root.join(&source.file);
    if !file.is_file() || source.line == 0 {
        return Err((
            422,
            format!(
                "The recorded source is no longer available: {}:{}.",
                file.display(),
                source.line
            ),
        ));
    }
    let mut location = file.into_os_string();
    location.push(format!(":{}:1", source.line));
    let mut command = Command::new(executable);
    if editor == "zed" {
        command.arg("--existing").arg(root).arg(location);
    } else {
        command.arg(root).arg("--goto").arg(location);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // Keep CLI diagnostics visible in the terminal without buffering an
        // unbounded pipe or waiting for an editor's inherited pipe to close.
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| {
            (
                502,
                format!("Could not start {name} ({executable}): {error}. Check that its command is installed and on PATH."),
            )
        })?;
    let deadline = Instant::now() + LAUNCH_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                return Err((
                    502,
                    format!(
                        "{name} exited unsuccessfully ({status}). Check the server terminal for editor diagnostics."
                    ),
                ));
            }
            Ok(None) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(20));
            }
            result => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(match result {
                    Err(error) => (502, format!("Could not check {name}'s launch: {error}")),
                    _ => (
                        504,
                        format!(
                            "{name}'s command did not finish within 5 seconds. Check the server terminal and try again."
                        ),
                    ),
                });
            }
        }
    }
}

fn respond_error(stream: &mut TcpStream, (status, error): HttpError) -> io::Result<()> {
    let body = serde_json::json!({"ok": false, "error": error}).to_string();
    respond(stream, status, "application/json", &body)
}

fn respond(stream: &mut TcpStream, status: u16, mime: &str, body: &str) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Content Too Large",
        415 => "Unsupported Media Type",
        422 => "Unprocessable Content",
        502 => "Bad Gateway",
        504 => "Gateway Timeout",
        _ => "Internal Server Error",
    };
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: frame-ancestors 'none'\r\nReferrer-Policy: no-referrer\r\n\r\n",
        body.len()
    );
    let deadline = Instant::now() + REQUEST_TIMEOUT;
    for mut bytes in [headers.as_bytes(), body.as_bytes()] {
        while !bytes.is_empty() {
            let remaining = deadline
                .checked_duration_since(Instant::now())
                .filter(|duration| !duration.is_zero())
                .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "Response timed out"))?;
            stream.set_write_timeout(Some(remaining))?;
            match stream.write(bytes) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(size) => bytes = &bytes[size..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    }
    Ok(())
}
