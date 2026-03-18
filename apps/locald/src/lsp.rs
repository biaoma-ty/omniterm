use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dashboard_contracts::{
    LspAnalysisStatus, LspDiagnostic, LspDiagnosticSeverity, LspDocumentAnalysis,
    LspDocumentAnalysisEnvelope, LspDocumentAnalysisRequest, LspDocumentPositionEnvelope,
    LspDocumentPositionInsight, LspDocumentPositionRequest, LspDocumentSymbol, LspHoverContent,
    LspLocation, LspServerInfo, LspServerStatus, LspServersEnvelope,
};
use serde_json::{json, Value};
use url::Url;

const RUST_ANALYZER_ID: &str = "rust-analyzer";
const ANALYSIS_TIMEOUT: Duration = Duration::from_secs(12);
const QUIET_TIMEOUT: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Default)]
pub struct LspService;

enum ReaderEvent {
    Message(Value),
    Error(String),
}

struct RustAnalyzerSession {
    child: Child,
    stdin: ChildStdin,
    reader: Receiver<ReaderEvent>,
    stderr_log: Arc<Mutex<String>>,
    document_uri: String,
    next_request_id: u64,
}

impl LspService {
    pub fn new() -> Self {
        Self
    }

    pub fn list_servers(&self) -> LspServersEnvelope {
        LspServersEnvelope {
            servers: vec![describe_rust_analyzer()],
        }
    }

    pub fn analyze_document(
        &self,
        request: LspDocumentAnalysisRequest,
    ) -> LspDocumentAnalysisEnvelope {
        let request_path = request.path.clone();
        let request_root = request.root.clone();

        let Some(language) = language_for_path(&request.path) else {
            return LspDocumentAnalysisEnvelope {
                analysis: build_analysis(
                    LspAnalysisStatus::Unsupported,
                    None,
                    request_root,
                    request_path,
                    "unknown",
                    Vec::new(),
                    Vec::new(),
                    Some("No LSP server is configured for this file type yet.".into()),
                ),
            };
        };

        let server = describe_rust_analyzer();
        if !server.available {
            return LspDocumentAnalysisEnvelope {
                analysis: build_analysis(
                    LspAnalysisStatus::Unavailable,
                    Some(RUST_ANALYZER_ID),
                    request_root,
                    request_path,
                    language,
                    Vec::new(),
                    Vec::new(),
                    Some("`rust-analyzer` is not installed or not available on PATH.".into()),
                ),
            };
        }

        let (root, path) = match resolve_target_paths(&request.root, &request.path) {
            Ok(targets) => targets,
            Err(error) => {
                return LspDocumentAnalysisEnvelope {
                    analysis: build_analysis(
                        LspAnalysisStatus::Failed,
                        Some(RUST_ANALYZER_ID),
                        request_root,
                        request_path,
                        language,
                        Vec::new(),
                        Vec::new(),
                        Some(error),
                    ),
                };
            }
        };

        match analyze_with_rust_analyzer(&root, &path) {
            Ok((diagnostics, symbols)) => LspDocumentAnalysisEnvelope {
                analysis: build_analysis(
                    LspAnalysisStatus::Ready,
                    Some(RUST_ANALYZER_ID),
                    root.display().to_string(),
                    path.display().to_string(),
                    language,
                    diagnostics,
                    symbols,
                    None,
                ),
            },
            Err(error) => LspDocumentAnalysisEnvelope {
                analysis: build_analysis(
                    LspAnalysisStatus::Failed,
                    Some(RUST_ANALYZER_ID),
                    root.display().to_string(),
                    path.display().to_string(),
                    language,
                    Vec::new(),
                    Vec::new(),
                    Some(error),
                ),
            },
        }
    }

    pub fn inspect_document_position(
        &self,
        request: LspDocumentPositionRequest,
    ) -> LspDocumentPositionEnvelope {
        let request_path = request.path.clone();
        let request_root = request.root.clone();

        let Some(_language) = language_for_path(&request.path) else {
            return LspDocumentPositionEnvelope {
                insight: build_position_insight(
                    LspAnalysisStatus::Unsupported,
                    None,
                    request_root,
                    request_path,
                    request.line,
                    request.column,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Some("No LSP server is configured for this file type yet.".into()),
                ),
            };
        };

        let server = describe_rust_analyzer();
        if !server.available {
            return LspDocumentPositionEnvelope {
                insight: build_position_insight(
                    LspAnalysisStatus::Unavailable,
                    Some(RUST_ANALYZER_ID),
                    request_root,
                    request_path,
                    request.line,
                    request.column,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Some("`rust-analyzer` is not installed or not available on PATH.".into()),
                ),
            };
        }

        let (root, path) = match resolve_target_paths(&request.root, &request.path) {
            Ok(targets) => targets,
            Err(error) => {
                return LspDocumentPositionEnvelope {
                    insight: build_position_insight(
                        LspAnalysisStatus::Failed,
                        Some(RUST_ANALYZER_ID),
                        request_root,
                        request_path,
                        request.line,
                        request.column,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Some(error),
                    ),
                };
            }
        };

        match inspect_with_rust_analyzer(&root, &path, request.line, request.column) {
            Ok((hover, definitions, references)) => LspDocumentPositionEnvelope {
                insight: build_position_insight(
                    LspAnalysisStatus::Ready,
                    Some(RUST_ANALYZER_ID),
                    root.display().to_string(),
                    path.display().to_string(),
                    request.line,
                    request.column,
                    hover,
                    definitions,
                    references,
                    None,
                ),
            },
            Err(error) => LspDocumentPositionEnvelope {
                insight: build_position_insight(
                    LspAnalysisStatus::Failed,
                    Some(RUST_ANALYZER_ID),
                    root.display().to_string(),
                    path.display().to_string(),
                    request.line,
                    request.column,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Some(error),
                ),
            },
        }
    }
}

fn build_analysis(
    status: LspAnalysisStatus,
    server_id: Option<&str>,
    root: String,
    path: String,
    language: &str,
    diagnostics: Vec<LspDiagnostic>,
    symbols: Vec<LspDocumentSymbol>,
    error: Option<String>,
) -> LspDocumentAnalysis {
    LspDocumentAnalysis {
        status,
        server_id: server_id.map(str::to_owned),
        root,
        path,
        language: language.into(),
        generated_at: now_timestamp(),
        diagnostics,
        symbols,
        error,
    }
}

fn build_position_insight(
    status: LspAnalysisStatus,
    server_id: Option<&str>,
    root: String,
    path: String,
    line: u32,
    column: u32,
    hover: Vec<LspHoverContent>,
    definitions: Vec<LspLocation>,
    references: Vec<LspLocation>,
    error: Option<String>,
) -> LspDocumentPositionInsight {
    LspDocumentPositionInsight {
        status,
        server_id: server_id.map(str::to_owned),
        root,
        path,
        line,
        column,
        generated_at: now_timestamp(),
        hover,
        definitions,
        references,
        error,
    }
}

fn describe_rust_analyzer() -> LspServerInfo {
    let executable = resolve_executable("rust-analyzer");
    let version = executable.as_ref().and_then(|path| {
        Command::new(path)
            .arg("--version")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|output| output.trim().to_string())
    });

    let available = executable.is_some();
    LspServerInfo {
        id: RUST_ANALYZER_ID.into(),
        label: "rust-analyzer".into(),
        language: "rust".into(),
        status: if available {
            LspServerStatus::Ready
        } else {
            LspServerStatus::Unavailable
        },
        available,
        version,
        command: vec!["rust-analyzer".into()],
        notes: if available {
            vec!["Provides real diagnostics and document symbols for Rust files.".into()]
        } else {
            vec!["Install rust-analyzer locally to enable Rust code intelligence.".into()]
        },
    }
}

impl RustAnalyzerSession {
    fn start(root: &Path, path: &Path) -> Result<Self, String> {
        let executable = resolve_executable("rust-analyzer").ok_or_else(|| {
            "`rust-analyzer` is not installed or not available on PATH.".to_string()
        })?;
        let document_uri = Url::from_file_path(path)
            .map_err(|_| format!("Failed to convert `{}` to a file URI.", path.display()))?
            .to_string();
        let text = fs::read_to_string(path)
            .map_err(|error| format!("Failed to read `{}`: {error}", path.display()))?;

        let mut child = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .current_dir(root)
            .spawn()
            .map_err(|error| format!("Failed to launch rust-analyzer: {error}"))?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| "rust-analyzer stdin was unavailable.".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "rust-analyzer stdout was unavailable.".to_string())?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| "rust-analyzer stderr was unavailable.".to_string())?;
        let stderr_log = Arc::new(Mutex::new(String::new()));

        let reader = spawn_reader(stdout);
        drain_stderr(stderr, Arc::clone(&stderr_log));

        let root_uri = Url::from_directory_path(root)
            .map_err(|_| format!("Failed to convert `{}` to a workspace URI.", root.display()))?
            .to_string();

        write_request(
            &mut stdin,
            1,
            "initialize",
            json!({
                "processId": null,
                "clientInfo": {
                    "name": "omniterm-locald",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "rootUri": root_uri,
                "workspaceFolders": [
                    {
                        "uri": root_uri,
                        "name": root.file_name().and_then(|name| name.to_str()).unwrap_or("workspace"),
                    }
                ],
                "capabilities": {
                    "textDocument": {
                        "documentSymbol": {
                            "hierarchicalDocumentSymbolSupport": true
                        }
                    }
                }
            }),
        )?;
        wait_for_response(&reader, 1, ANALYSIS_TIMEOUT)?;
        write_notification(&mut stdin, "initialized", json!({}))?;
        write_notification(
            &mut stdin,
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": document_uri,
                    "languageId": "rust",
                    "version": 1,
                    "text": text,
                }
            }),
        )?;

        Ok(Self {
            child,
            stdin,
            reader,
            stderr_log,
            document_uri,
            next_request_id: 2,
        })
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let request_id = self.next_request_id;
        self.next_request_id += 1;
        write_request(&mut self.stdin, request_id, method, params)?;
        wait_for_response(&self.reader, request_id, ANALYSIS_TIMEOUT)
    }

    fn shutdown(&mut self) {
        shutdown_rust_analyzer(&mut self.child, &mut self.stdin, &self.reader);
    }

    fn with_stderr_context(&self, error: String) -> String {
        let stderr = stderr_tail(&self.stderr_log);
        if stderr.is_empty() {
            error
        } else {
            format!("{error}\nrust-analyzer stderr:\n{stderr}")
        }
    }

    fn document_uri(&self) -> &str {
        &self.document_uri
    }
}

fn resolve_target_paths(root: &str, path: &str) -> Result<(PathBuf, PathBuf), String> {
    let current_dir = env::current_dir().map_err(|error| error.to_string())?;
    let raw_path = PathBuf::from(path);
    let document_path = if raw_path.is_absolute() {
        raw_path
    } else if root.trim().is_empty() {
        current_dir.join(raw_path)
    } else {
        PathBuf::from(root).join(raw_path)
    };

    if !document_path.is_file() {
        return Err(format!(
            "Unable to analyze `{}` because the file is missing.",
            document_path.display()
        ));
    }

    let document_path = document_path
        .canonicalize()
        .map_err(|error| format!("Failed to resolve `{}`: {error}", document_path.display()))?;

    let root_path = if !root.trim().is_empty() {
        let requested_root = PathBuf::from(root);
        if requested_root.is_absolute() {
            requested_root
        } else {
            current_dir.join(requested_root)
        }
    } else {
        discover_workspace_root(&document_path)?
    };

    if !root_path.exists() {
        return Err(format!(
            "Workspace root `{}` does not exist.",
            root_path.display()
        ));
    }

    let root_path = root_path
        .canonicalize()
        .map_err(|error| format!("Failed to resolve `{}`: {error}", root_path.display()))?;

    if !root_path.join("Cargo.toml").is_file() && !root_path.join("rust-project.json").is_file() {
        return Err(format!(
            "Workspace root `{}` is missing Cargo.toml or rust-project.json.",
            root_path.display()
        ));
    }

    Ok((root_path, document_path))
}

fn discover_workspace_root(document_path: &Path) -> Result<PathBuf, String> {
    for ancestor in document_path.ancestors() {
        if ancestor.join("Cargo.toml").is_file() || ancestor.join("rust-project.json").is_file() {
            return Ok(ancestor.to_path_buf());
        }
    }

    Err(format!(
        "Unable to infer a Rust workspace root for `{}`.",
        document_path.display()
    ))
}

fn analyze_with_rust_analyzer(
    root: &Path,
    path: &Path,
) -> Result<(Vec<LspDiagnostic>, Vec<LspDocumentSymbol>), String> {
    let mut session = RustAnalyzerSession::start(root, path)?;
    let request_id = session.next_request_id;
    session.next_request_id += 1;
    let document_uri = session.document_uri().to_string();
    write_request(
        &mut session.stdin,
        request_id,
        "textDocument/documentSymbol",
        json!({
            "textDocument": {
                "uri": document_uri,
            }
        }),
    )?;

    let result = collect_analysis(&session.reader, request_id, &document_uri);
    session.shutdown();
    result.map_err(|error| session.with_stderr_context(error))
}

fn inspect_with_rust_analyzer(
    root: &Path,
    path: &Path,
    line: u32,
    column: u32,
) -> Result<(Vec<LspHoverContent>, Vec<LspLocation>, Vec<LspLocation>), String> {
    let mut session = RustAnalyzerSession::start(root, path)?;
    let position = json!({
        "line": line.saturating_sub(1),
        "character": column.saturating_sub(1),
    });
    let document = json!({
        "uri": session.document_uri(),
    });

    let hover = session
        .request(
            "textDocument/hover",
            json!({
                "textDocument": document.clone(),
                "position": position.clone(),
            }),
        )
        .map(|response| parse_hover_contents(response.get("result")))?;
    let definitions = session
        .request(
            "textDocument/definition",
            json!({
                "textDocument": document.clone(),
                "position": position.clone(),
            }),
        )
        .map(|response| dedupe_locations(parse_locations(response.get("result"))))?;
    let references = session
        .request(
            "textDocument/references",
            json!({
                "textDocument": document,
                "position": position,
                "context": {
                    "includeDeclaration": true,
                }
            }),
        )
        .map(|response| dedupe_locations(parse_locations(response.get("result"))))?;

    session.shutdown();
    Ok((hover, definitions, references))
}

fn collect_analysis(
    reader: &Receiver<ReaderEvent>,
    document_symbol_id: u64,
    uri: &str,
) -> Result<(Vec<LspDiagnostic>, Vec<LspDocumentSymbol>), String> {
    let started_at = Instant::now();
    let mut diagnostics = Vec::new();
    let mut symbols = None;
    let mut quiet_deadline = None;
    let mut last_error = None;

    while started_at.elapsed() < ANALYSIS_TIMEOUT {
        let timeout = quiet_deadline
            .map(|deadline: Instant| {
                deadline
                    .saturating_duration_since(Instant::now())
                    .min(Duration::from_millis(250))
            })
            .unwrap_or(Duration::from_millis(250));

        match reader.recv_timeout(timeout) {
            Ok(ReaderEvent::Message(message)) => {
                if response_id(&message) == Some(document_symbol_id) {
                    if let Some(error) = response_error(&message) {
                        return Err(error);
                    }
                    symbols = Some(parse_document_symbols(message.get("result")));
                    quiet_deadline = Some(Instant::now() + QUIET_TIMEOUT);
                    continue;
                }

                if message
                    .get("method")
                    .and_then(Value::as_str)
                    .is_some_and(|method| method == "textDocument/publishDiagnostics")
                {
                    if let Some(next) = parse_publish_diagnostics(message.get("params"), uri) {
                        diagnostics = next;
                        if symbols.is_some() {
                            quiet_deadline = Some(Instant::now() + QUIET_TIMEOUT);
                        }
                    }
                }
            }
            Ok(ReaderEvent::Error(error)) => {
                last_error = Some(error);
                if symbols.is_some() {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if symbols.is_some() && quiet_deadline.is_some() {
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                break;
            }
        }
    }

    let symbols = symbols.ok_or_else(|| {
        last_error.unwrap_or_else(|| {
            "rust-analyzer did not return document symbols before the timeout.".into()
        })
    })?;

    Ok((diagnostics, symbols))
}

fn spawn_reader(stdout: ChildStdout) -> Receiver<ReaderEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            match read_lsp_message(&mut reader) {
                Ok(Some(message)) => {
                    if tx.send(ReaderEvent::Message(message)).is_err() {
                        break;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    let _ = tx.send(ReaderEvent::Error(error));
                    break;
                }
            }
        }
    });
    rx
}

fn drain_stderr(stderr: ChildStderr, buffer: Arc<Mutex<String>>) {
    thread::spawn(move || {
        let mut reader = BufReader::new(stderr);
        let mut line = String::new();

        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                let mut log = buffer.lock().expect("stderr buffer lock poisoned");
                if !log.is_empty() {
                    log.push('\n');
                }
                log.push_str(trimmed);
                if log.len() > 8_000 {
                    let keep_from = log.len().saturating_sub(8_000);
                    let trimmed_log = log[keep_from..].to_string();
                    *log = trimmed_log;
                }
            }
            line.clear();
        }
    });
}

fn shutdown_rust_analyzer(
    child: &mut Child,
    stdin: &mut dyn Write,
    reader: &Receiver<ReaderEvent>,
) {
    let shutdown_id = 9_999_u64;
    let _ = write_request(stdin, shutdown_id, "shutdown", Value::Null);
    let _ = wait_for_response(reader, shutdown_id, Duration::from_secs(2));
    let _ = write_notification(stdin, "exit", Value::Null);
    let _ = stdin.flush();

    for _ in 0..10 {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(_) => break,
        }
    }

    let _ = child.kill();
    let _ = child.wait();
}

fn wait_for_response(
    reader: &Receiver<ReaderEvent>,
    request_id: u64,
    timeout: Duration,
) -> Result<Value, String> {
    let started_at = Instant::now();

    while started_at.elapsed() < timeout {
        let remaining = timeout.saturating_sub(started_at.elapsed());
        match reader.recv_timeout(remaining.min(Duration::from_millis(250))) {
            Ok(ReaderEvent::Message(message)) => {
                if response_id(&message) != Some(request_id) {
                    continue;
                }
                if let Some(error) = response_error(&message) {
                    return Err(error);
                }
                return Ok(message);
            }
            Ok(ReaderEvent::Error(error)) => return Err(error),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                return Err("rust-analyzer closed the LSP stream unexpectedly.".into())
            }
        }
    }

    Err(format!(
        "Timed out waiting for rust-analyzer response to request {request_id}."
    ))
}

fn response_id(message: &Value) -> Option<u64> {
    match message.get("id")? {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.parse().ok(),
        _ => None,
    }
}

fn response_error(message: &Value) -> Option<String> {
    let error = message.get("error")?;
    let code = error
        .get("code")
        .and_then(Value::as_i64)
        .unwrap_or_default();
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("Unknown LSP error");
    Some(format!("rust-analyzer request failed ({code}): {message}"))
}

fn parse_publish_diagnostics(params: Option<&Value>, uri: &str) -> Option<Vec<LspDiagnostic>> {
    let params = params?;
    if params.get("uri").and_then(Value::as_str)? != uri {
        return None;
    }

    Some(
        params
            .get("diagnostics")
            .and_then(Value::as_array)
            .map(|diagnostics| diagnostics.iter().map(parse_diagnostic).collect())
            .unwrap_or_default(),
    )
}

fn parse_diagnostic(value: &Value) -> LspDiagnostic {
    let start = value.pointer("/range/start").unwrap_or(&Value::Null);
    let end = value.pointer("/range/end").unwrap_or(start);
    let code = match value.get("code") {
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    };

    LspDiagnostic {
        line: start
            .get("line")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        column: start
            .get("character")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        end_line: end.get("line").and_then(Value::as_u64).unwrap_or_default() as u32 + 1,
        end_column: end
            .get("character")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        severity: diagnostic_severity(
            value.get("severity").and_then(Value::as_u64).unwrap_or(2) as u32
        ),
        message: value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Unknown diagnostic")
            .to_string(),
        source: value
            .get("source")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        code,
    }
}

fn parse_document_symbols(result: Option<&Value>) -> Vec<LspDocumentSymbol> {
    let Some(Value::Array(symbols)) = result else {
        return Vec::new();
    };

    symbols
        .iter()
        .map(|symbol| {
            if symbol.get("selectionRange").is_some() {
                parse_document_symbol(symbol)
            } else {
                parse_symbol_information(symbol)
            }
        })
        .collect()
}

fn parse_hover_contents(result: Option<&Value>) -> Vec<LspHoverContent> {
    let Some(result) = result else {
        return Vec::new();
    };

    match result.get("contents") {
        Some(Value::Array(items)) => items.iter().filter_map(parse_hover_content).collect(),
        Some(value) => parse_hover_content(value).into_iter().collect(),
        None => Vec::new(),
    }
}

fn parse_hover_content(value: &Value) -> Option<LspHoverContent> {
    match value {
        Value::String(text) => Some(LspHoverContent {
            kind: None,
            value: text.clone(),
        }),
        Value::Object(_) => {
            let content = value
                .get("value")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            if content.is_empty() {
                return None;
            }

            Some(LspHoverContent {
                kind: value
                    .get("language")
                    .or_else(|| value.get("kind"))
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
                value: content,
            })
        }
        _ => None,
    }
}

fn parse_locations(result: Option<&Value>) -> Vec<LspLocation> {
    match result {
        Some(Value::Array(items)) => items.iter().filter_map(parse_location).collect(),
        Some(value) => parse_location(value).into_iter().collect(),
        None => Vec::new(),
    }
}

fn parse_location(value: &Value) -> Option<LspLocation> {
    let (uri, range) = if let Some(target_uri) = value.get("targetUri").and_then(Value::as_str) {
        let range = value
            .get("targetSelectionRange")
            .or_else(|| value.get("targetRange"))
            .or_else(|| value.get("range"))?;
        (target_uri, range)
    } else {
        (
            value.get("uri").and_then(Value::as_str)?,
            value.get("range")?,
        )
    };

    let start = range.get("start").unwrap_or(&Value::Null);
    let end = range.get("end").unwrap_or(start);

    Some(LspLocation {
        path: location_path_from_uri(uri),
        line: start
            .get("line")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        column: start
            .get("character")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        end_line: end.get("line").and_then(Value::as_u64).unwrap_or_default() as u32 + 1,
        end_column: end
            .get("character")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
    })
}

fn location_path_from_uri(uri: &str) -> String {
    Url::parse(uri)
        .ok()
        .and_then(|url| url.to_file_path().ok())
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| uri.to_string())
}

fn dedupe_locations(locations: Vec<LspLocation>) -> Vec<LspLocation> {
    let mut deduped = Vec::with_capacity(locations.len());
    for location in locations {
        if !deduped.iter().any(|existing| existing == &location) {
            deduped.push(location);
        }
    }
    deduped
}

fn parse_document_symbol(value: &Value) -> LspDocumentSymbol {
    let range = value.get("range").unwrap_or(&Value::Null);
    let start = range.get("start").unwrap_or(&Value::Null);
    let end = range.get("end").unwrap_or(start);

    LspDocumentSymbol {
        name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("symbol")
            .to_string(),
        kind: symbol_kind_name(
            value
                .get("kind")
                .and_then(Value::as_u64)
                .unwrap_or_default() as u32,
        )
        .into(),
        detail: value
            .get("detail")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .filter(|detail| !detail.is_empty()),
        line: start
            .get("line")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        end_line: end.get("line").and_then(Value::as_u64).unwrap_or_default() as u32 + 1,
        children: value
            .get("children")
            .and_then(Value::as_array)
            .map(|children| children.iter().map(parse_document_symbol).collect())
            .unwrap_or_default(),
    }
}

fn parse_symbol_information(value: &Value) -> LspDocumentSymbol {
    let range = value.pointer("/location/range").unwrap_or(&Value::Null);
    let start = range.get("start").unwrap_or(&Value::Null);
    let end = range.get("end").unwrap_or(start);

    LspDocumentSymbol {
        name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("symbol")
            .to_string(),
        kind: symbol_kind_name(
            value
                .get("kind")
                .and_then(Value::as_u64)
                .unwrap_or_default() as u32,
        )
        .into(),
        detail: value
            .get("containerName")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .filter(|detail| !detail.is_empty()),
        line: start
            .get("line")
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32
            + 1,
        end_line: end.get("line").and_then(Value::as_u64).unwrap_or_default() as u32 + 1,
        children: Vec::new(),
    }
}

fn diagnostic_severity(level: u32) -> LspDiagnosticSeverity {
    match level {
        1 => LspDiagnosticSeverity::Error,
        2 => LspDiagnosticSeverity::Warning,
        3 => LspDiagnosticSeverity::Information,
        4 => LspDiagnosticSeverity::Hint,
        _ => LspDiagnosticSeverity::Warning,
    }
}

fn symbol_kind_name(kind: u32) -> &'static str {
    match kind {
        1 => "File",
        2 => "Module",
        3 => "Namespace",
        4 => "Package",
        5 => "Class",
        6 => "Method",
        7 => "Property",
        8 => "Field",
        9 => "Constructor",
        10 => "Enum",
        11 => "Interface",
        12 => "Function",
        13 => "Variable",
        14 => "Constant",
        15 => "String",
        16 => "Number",
        17 => "Boolean",
        18 => "Array",
        19 => "Object",
        20 => "Key",
        21 => "Null",
        22 => "EnumMember",
        23 => "Struct",
        24 => "Event",
        25 => "Operator",
        26 => "TypeParameter",
        _ => "Symbol",
    }
}

fn write_request(
    writer: &mut dyn Write,
    id: u64,
    method: &str,
    params: Value,
) -> Result<(), String> {
    write_lsp_message(
        writer,
        &json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        }),
    )
}

fn write_notification(writer: &mut dyn Write, method: &str, params: Value) -> Result<(), String> {
    write_lsp_message(
        writer,
        &json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        }),
    )
}

fn write_lsp_message(writer: &mut dyn Write, payload: &Value) -> Result<(), String> {
    let body = serde_json::to_vec(payload)
        .map_err(|error| format!("Failed to serialize LSP payload: {error}"))?;
    writer
        .write_all(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes())
        .and_then(|_| writer.write_all(&body))
        .and_then(|_| writer.flush())
        .map_err(|error| format!("Failed to write LSP payload: {error}"))
}

fn read_lsp_message(reader: &mut dyn BufRead) -> Result<Option<Value>, String> {
    let mut content_length = None;

    loop {
        let mut header = String::new();
        let bytes_read = reader
            .read_line(&mut header)
            .map_err(|error| format!("Failed to read LSP header: {error}"))?;

        if bytes_read == 0 {
            return if content_length.is_none() {
                Ok(None)
            } else {
                Err("Unexpected EOF while reading an LSP message.".into())
            };
        }

        let header = header.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break;
        }

        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("Content-Length") {
                content_length =
                    Some(value.trim().parse::<usize>().map_err(|error| {
                        format!("Invalid LSP content length `{value}`: {error}")
                    })?);
            }
        }
    }

    let content_length = content_length
        .ok_or_else(|| "LSP message was missing a Content-Length header.".to_string())?;
    let mut body = vec![0_u8; content_length];
    reader
        .read_exact(&mut body)
        .map_err(|error| format!("Failed to read LSP message body: {error}"))?;

    serde_json::from_slice(&body)
        .map_err(|error| format!("Failed to parse LSP JSON payload: {error}"))
}

fn stderr_tail(buffer: &Arc<Mutex<String>>) -> String {
    buffer.lock().expect("stderr buffer lock poisoned").clone()
}

fn now_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}

fn language_for_path(path: &str) -> Option<&'static str> {
    match Path::new(path).extension().and_then(|ext| ext.to_str()) {
        Some("rs") => Some("rust"),
        _ => None,
    }
}

fn resolve_executable(program: &str) -> Option<PathBuf> {
    if program.contains(std::path::MAIN_SEPARATOR) {
        let path = PathBuf::from(program);
        return path.is_file().then_some(path);
    }

    let path_var = env::var_os("PATH")?;
    env::split_paths(&path_var)
        .map(|directory| directory.join(program))
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parse_publish_diagnostics_maps_lsp_fields() {
        let diagnostics = parse_publish_diagnostics(
            Some(&json!({
                "uri": "file:///tmp/src/lib.rs",
                "diagnostics": [
                    {
                        "range": {
                            "start": { "line": 4, "character": 2 },
                            "end": { "line": 4, "character": 9 }
                        },
                        "severity": 1,
                        "message": "mismatched types",
                        "source": "rust-analyzer",
                        "code": "E0308"
                    }
                ]
            })),
            "file:///tmp/src/lib.rs",
        )
        .expect("matching uri should parse");

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 5);
        assert_eq!(diagnostics[0].column, 3);
        assert_eq!(diagnostics[0].end_line, 5);
        assert_eq!(diagnostics[0].end_column, 10);
        assert_eq!(diagnostics[0].severity, LspDiagnosticSeverity::Error);
        assert_eq!(diagnostics[0].message, "mismatched types");
        assert_eq!(diagnostics[0].source.as_deref(), Some("rust-analyzer"));
        assert_eq!(diagnostics[0].code.as_deref(), Some("E0308"));

        assert!(parse_publish_diagnostics(
            Some(&json!({
                "uri": "file:///tmp/src/other.rs",
                "diagnostics": []
            })),
            "file:///tmp/src/lib.rs"
        )
        .is_none());
    }

    #[test]
    fn parse_document_symbols_supports_both_lsp_shapes() {
        let symbols = parse_document_symbols(Some(&json!([
            {
                "name": "WorkspaceState",
                "kind": 23,
                "detail": "struct",
                "range": {
                    "start": { "line": 10, "character": 0 },
                    "end": { "line": 24, "character": 1 }
                },
                "selectionRange": {
                    "start": { "line": 10, "character": 7 },
                    "end": { "line": 10, "character": 21 }
                },
                "children": [
                    {
                        "name": "repository",
                        "kind": 8,
                        "range": {
                            "start": { "line": 11, "character": 4 },
                            "end": { "line": 11, "character": 22 }
                        },
                        "selectionRange": {
                            "start": { "line": 11, "character": 4 },
                            "end": { "line": 11, "character": 14 }
                        }
                    }
                ]
            },
            {
                "name": "build_router",
                "kind": 12,
                "containerName": "impl LocaldApp",
                "location": {
                    "range": {
                        "start": { "line": 40, "character": 0 },
                        "end": { "line": 65, "character": 1 }
                    }
                }
            }
        ])));

        assert_eq!(symbols.len(), 2);
        assert_eq!(symbols[0].name, "WorkspaceState");
        assert_eq!(symbols[0].kind, "Struct");
        assert_eq!(symbols[0].line, 11);
        assert_eq!(symbols[0].children.len(), 1);
        assert_eq!(symbols[0].children[0].name, "repository");
        assert_eq!(symbols[1].name, "build_router");
        assert_eq!(symbols[1].kind, "Function");
        assert_eq!(symbols[1].detail.as_deref(), Some("impl LocaldApp"));
    }

    #[test]
    fn parse_hover_contents_supports_marked_strings_and_markup_content() {
        let hover = parse_hover_contents(Some(&json!({
            "contents": [
                {
                    "language": "rust",
                    "value": "fn helper(value: i32) -> i32"
                },
                {
                    "kind": "markdown",
                    "value": "**helper** adds one"
                },
                "plain fallback"
            ]
        })));

        assert_eq!(hover.len(), 3);
        assert_eq!(hover[0].kind.as_deref(), Some("rust"));
        assert!(hover[0].value.contains("fn helper"));
        assert_eq!(hover[1].kind.as_deref(), Some("markdown"));
        assert_eq!(hover[2].kind, None);
        assert_eq!(hover[2].value, "plain fallback");
    }

    #[test]
    fn parse_locations_supports_location_and_location_link_shapes() {
        let locations = parse_locations(Some(&json!([
            {
                "uri": "file:///tmp/demo/src/lib.rs",
                "range": {
                    "start": { "line": 5, "character": 4 },
                    "end": { "line": 5, "character": 10 }
                }
            },
            {
                "targetUri": "file:///tmp/demo/src/lib.rs",
                "targetSelectionRange": {
                    "start": { "line": 1, "character": 7 },
                    "end": { "line": 1, "character": 13 }
                }
            }
        ])));

        assert_eq!(locations.len(), 2);
        assert!(locations[0].path.ends_with("/tmp/demo/src/lib.rs"));
        assert_eq!(locations[0].line, 6);
        assert_eq!(locations[0].column, 5);
        assert_eq!(locations[1].line, 2);
        assert_eq!(locations[1].end_column, 14);
    }

    #[test]
    fn dedupe_locations_removes_exact_duplicates() {
        let location = LspLocation {
            path: "/tmp/demo/src/lib.rs".into(),
            line: 7,
            column: 5,
            end_line: 7,
            end_column: 11,
        };

        let deduped = dedupe_locations(vec![location.clone(), location.clone()]);

        assert_eq!(deduped, vec![location]);
    }

    #[test]
    fn resolve_target_paths_expands_relative_paths_from_workspace_root() {
        let tempdir = tempdir().expect("tempdir");
        let root = tempdir.path();
        fs::create_dir_all(root.join("src")).expect("create src");
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        )
        .expect("write Cargo.toml");
        fs::write(root.join("src").join("lib.rs"), "pub fn demo() {}\n").expect("write lib.rs");

        let (resolved_root, resolved_path) =
            resolve_target_paths(&root.display().to_string(), "src/lib.rs").expect("resolve path");

        assert_eq!(resolved_root, root.canonicalize().expect("canonical root"));
        assert_eq!(
            resolved_path,
            root.join("src")
                .join("lib.rs")
                .canonicalize()
                .expect("canonical path")
        );
    }

    #[test]
    fn analyze_document_marks_non_rust_files_as_unsupported() {
        let service = LspService::new();
        let envelope = service.analyze_document(LspDocumentAnalysisRequest {
            root: "/tmp/workspace".into(),
            path: "/tmp/workspace/README.md".into(),
        });

        assert_eq!(envelope.analysis.status, LspAnalysisStatus::Unsupported);
        assert_eq!(envelope.analysis.language, "unknown");
        assert!(envelope.analysis.diagnostics.is_empty());
        assert!(envelope.analysis.symbols.is_empty());
        assert_eq!(
            envelope.analysis.error.as_deref(),
            Some("No LSP server is configured for this file type yet.")
        );
    }

    #[test]
    fn inspect_document_position_marks_non_rust_files_as_unsupported() {
        let service = LspService::new();
        let envelope = service.inspect_document_position(LspDocumentPositionRequest {
            root: "/tmp/workspace".into(),
            path: "/tmp/workspace/README.md".into(),
            line: 3,
            column: 1,
        });

        assert_eq!(envelope.insight.status, LspAnalysisStatus::Unsupported);
        assert_eq!(envelope.insight.line, 3);
        assert_eq!(envelope.insight.column, 1);
        assert!(envelope.insight.hover.is_empty());
        assert!(envelope.insight.definitions.is_empty());
        assert!(envelope.insight.references.is_empty());
        assert_eq!(
            envelope.insight.error.as_deref(),
            Some("No LSP server is configured for this file type yet.")
        );
    }
}
