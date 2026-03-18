use std::collections::HashMap;
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStderr, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use dashboard_contracts::{
    AgentApprovalPolicy, AgentEvent, AgentEventKind, AgentEventsEnvelope, AgentExecutionPolicy,
    AgentPendingApproval, AgentProvider, AgentProviderKind, AgentProviderTestRequest,
    AgentProviderTestResult, AgentProvidersEnvelope, AgentSession, AgentSessionApprovalRequest,
    AgentSessionEnvelope, AgentSessionInputRequest, AgentSessionProviderConfig, AgentSessionStatus,
    AgentSessionsEnvelope, AgentTransport, CreateAgentSessionRequest,
};
use serde_json::{json, Value};

#[derive(Clone, Default)]
pub struct AgentService {
    inner: Arc<AgentServiceInner>,
}

#[derive(Default)]
struct AgentServiceInner {
    sessions: RwLock<HashMap<String, SessionRecord>>,
    processes: RwLock<HashMap<String, ActiveProcess>>,
    next_session_id: AtomicU64,
    next_event_id: AtomicU64,
    cli_provider: CliProvider,
    api_provider: ApiProvider,
}

#[derive(Debug, Clone)]
struct SessionRecord {
    session: AgentSession,
    provider: AgentProvider,
    provider_config: AgentSessionProviderConfig,
    events: Vec<AgentEvent>,
    cli_state: Option<CliSessionState>,
    pending_input: Option<String>,
}

struct ActiveProcess {
    child: Arc<Mutex<Option<Child>>>,
}

#[derive(Debug, Clone)]
struct CliSessionState {
    adapter: CliAdapterKind,
    external_session_id: Option<String>,
}

#[derive(Debug, Clone)]
struct CliRunRequest {
    session_id: String,
    adapter: CliAdapterKind,
    program: String,
    args: Vec<String>,
    cwd: PathBuf,
    stdin: Option<String>,
    summary: String,
}

#[derive(Debug, Clone)]
struct ApiRunRequest {
    session_id: String,
    request_url: String,
    model: String,
    api_key: String,
    messages: Vec<ApiMessage>,
    summary: String,
}

#[derive(Debug, Clone)]
struct ApiMessage {
    role: String,
    content: String,
}

struct SpawnedCliProcess {
    child: Arc<Mutex<Option<Child>>>,
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliAdapterKind {
    CodexExecJson,
    ClaudePrintStreamJson,
    GenericStdio,
}

#[derive(Debug, Clone, Copy)]
enum CliStreamSource {
    Stdout,
    Stderr,
}

#[derive(Debug, Clone, Copy, Default)]
struct CliProvider;

#[derive(Debug, Clone, Copy, Default)]
struct ApiProvider;

impl AgentService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list_providers(&self) -> AgentProvidersEnvelope {
        AgentProvidersEnvelope {
            providers: vec![
                self.inner.cli_provider.describe(),
                self.inner.api_provider.describe(),
            ],
        }
    }

    pub fn list_sessions(&self) -> AgentSessionsEnvelope {
        let sessions = self
            .inner
            .sessions
            .read()
            .expect("agent sessions lock poisoned")
            .values()
            .map(|record| record.session.clone())
            .collect::<Vec<_>>();

        AgentSessionsEnvelope { sessions }
    }

    pub fn create_session(
        &self,
        request: CreateAgentSessionRequest,
    ) -> Result<AgentSessionEnvelope, String> {
        let provider = self.resolve_provider(&request.provider_id)?;
        let cwd = resolve_cwd(request.cwd.as_deref())?;
        let execution_policy = request.execution_policy.clone().unwrap_or_default();
        ensure_provider_allowed(&provider, &execution_policy)?;
        let title = request
            .title
            .clone()
            .unwrap_or_else(|| summarize_prompt(&request.prompt));
        let session_id = format!(
            "session-{}",
            self.inner.next_session_id.fetch_add(1, Ordering::Relaxed) + 1
        );
        let created_at = now_timestamp();
        let mut record = SessionRecord {
            session: AgentSession {
                id: session_id.clone(),
                title,
                provider_id: provider.id.clone(),
                provider_kind: provider.kind,
                cwd: cwd.display().to_string(),
                model: request
                    .model
                    .clone()
                    .or_else(|| provider.default_model.clone()),
                status: AgentSessionStatus::Queued,
                created_at: created_at.clone(),
                updated_at: created_at,
                prompt: request.prompt.clone(),
                execution_policy,
                pending_approval: None,
                last_error: None,
            },
            provider,
            provider_config: request.provider_config.clone().unwrap_or(
                AgentSessionProviderConfig {
                    command: None,
                    base_url: None,
                    auth_env: None,
                    api_key: None,
                },
            ),
            events: Vec::new(),
            cli_state: None,
            pending_input: None,
        };

        append_status_event(
            &self.inner.next_event_id,
            &mut record,
            AgentSessionStatus::Queued,
            "Agent session created.",
        );

        match record.provider.kind {
            AgentProviderKind::Cli => self
                .inner
                .cli_provider
                .bootstrap(&self.inner.next_event_id, &mut record),
            AgentProviderKind::Api => self
                .inner
                .api_provider
                .bootstrap(&self.inner.next_event_id, &mut record),
        }

        let response = AgentSessionEnvelope {
            session: record.session.clone(),
            events: record.events.clone(),
        };

        self.inner
            .sessions
            .write()
            .expect("agent sessions lock poisoned")
            .insert(session_id, record);

        Ok(response)
    }

    pub fn test_provider(
        &self,
        request: AgentProviderTestRequest,
    ) -> Result<AgentProviderTestResult, String> {
        let provider = self.resolve_provider(&request.provider_id)?;
        let config = request
            .provider_config
            .unwrap_or(AgentSessionProviderConfig {
                command: None,
                base_url: None,
                auth_env: None,
                api_key: None,
            });

        match provider.kind {
            AgentProviderKind::Cli => {
                self.inner
                    .cli_provider
                    .test(provider, config, request.model.as_deref())
            }
            AgentProviderKind::Api => {
                self.inner
                    .api_provider
                    .test(provider, config, request.model.as_deref())
            }
        }
    }

    pub fn get_session(&self, session_id: &str) -> Result<AgentSessionEnvelope, String> {
        self.inner.current_envelope(session_id)
    }

    pub fn get_events(
        &self,
        session_id: &str,
        since: Option<u64>,
    ) -> Result<AgentEventsEnvelope, String> {
        let sessions = self
            .inner
            .sessions
            .read()
            .expect("agent sessions lock poisoned");
        let record = sessions
            .get(session_id)
            .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;

        let events = record
            .events
            .iter()
            .filter(|event| since.map(|cursor| event.id > cursor).unwrap_or(true))
            .cloned()
            .collect::<Vec<_>>();

        Ok(AgentEventsEnvelope {
            session: record.session.clone(),
            events,
            next_event_id: self.inner.next_event_id.load(Ordering::Relaxed) + 1,
        })
    }

    pub fn submit_input(
        &self,
        session_id: &str,
        input: AgentSessionInputRequest,
    ) -> Result<AgentSessionEnvelope, String> {
        let (provider_kind, approval_queued) = {
            let mut sessions = self
                .inner
                .sessions
                .write()
                .expect("agent sessions lock poisoned");
            let record = sessions
                .get_mut(session_id)
                .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;

            if matches!(
                record.session.status,
                AgentSessionStatus::Cancelled | AgentSessionStatus::Completed
            ) {
                return Err(format!(
                    "Agent session {} is no longer accepting input.",
                    record.session.id
                ));
            }

            if matches!(record.session.status, AgentSessionStatus::Running) {
                return Err(format!(
                    "Agent session {} is still running. Wait for it to finish before sending another prompt.",
                    record.session.id
                ));
            }

            if matches!(record.session.status, AgentSessionStatus::AwaitingApproval) {
                return Err(format!(
                    "Agent session {} is waiting for approval. Approve or reject the pending run before sending more input.",
                    record.session.id
                ));
            }

            ensure_provider_allowed(&record.provider, &record.session.execution_policy)?;

            append_event(
                &self.inner.next_event_id,
                record,
                AgentEventKind::Input,
                Some("user"),
                Some(input.text.clone()),
                None,
            );

            if requires_run_approval(record) {
                queue_pending_approval(&self.inner.next_event_id, record, input.text.clone());
                (record.provider.kind, true)
            } else {
                (record.provider.kind, false)
            }
        };

        if approval_queued {
            return self.get_session(session_id);
        }

        self.start_provider_run(session_id, provider_kind, input.text)?;

        self.get_session(session_id)
    }

    pub fn resolve_approval(
        &self,
        session_id: &str,
        request: AgentSessionApprovalRequest,
    ) -> Result<AgentSessionEnvelope, String> {
        let (provider_kind, pending_input) = {
            let mut sessions = self
                .inner
                .sessions
                .write()
                .expect("agent sessions lock poisoned");
            let record = sessions
                .get_mut(session_id)
                .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;
            let pending = record.session.pending_approval.take().ok_or_else(|| {
                format!(
                    "Agent session {} does not have a pending approval.",
                    record.session.id
                )
            })?;
            let pending_input = record
                .pending_input
                .take()
                .unwrap_or_else(|| pending.input.clone());

            if request.approved {
                append_event(
                    &self.inner.next_event_id,
                    record,
                    AgentEventKind::System,
                    None,
                    Some("Execution approved.".into()),
                    Some(pending.summary),
                );
                (record.provider.kind, Some(pending_input))
            } else {
                append_event(
                    &self.inner.next_event_id,
                    record,
                    AgentEventKind::System,
                    None,
                    Some("Execution rejected.".into()),
                    Some(pending.reason),
                );
                append_status_event(
                    &self.inner.next_event_id,
                    record,
                    AgentSessionStatus::WaitingInput,
                    "Awaiting the next approved input.",
                );
                (record.provider.kind, None)
            }
        };

        if let Some(input) = pending_input {
            self.start_provider_run(session_id, provider_kind, input)?;
        }

        self.get_session(session_id)
    }

    pub fn cancel_session(&self, session_id: &str) -> Result<AgentSessionEnvelope, String> {
        let child = {
            let processes = self
                .inner
                .processes
                .read()
                .expect("agent process lock poisoned");
            processes
                .get(session_id)
                .map(|process| Arc::clone(&process.child))
        };

        if let Some(child) = child {
            if let Some(child) = child
                .lock()
                .expect("agent process child lock poisoned")
                .as_mut()
            {
                let _ = child.kill();
            }
            self.inner.append_event_to_session(
                session_id,
                AgentEventKind::System,
                None,
                Some("Cancellation signal sent to the running CLI process.".into()),
                None,
            );
        }

        self.inner.append_status_to_session(
            session_id,
            AgentSessionStatus::Cancelled,
            "Agent session cancelled.",
        )?;

        self.get_session(session_id)
    }

    fn resolve_provider(&self, provider_id: &str) -> Result<AgentProvider, String> {
        let provider = match provider_id {
            "cli-local" => self.inner.cli_provider.describe(),
            "api-remote" => self.inner.api_provider.describe(),
            _ => return Err(format!("Unknown provider: {provider_id}")),
        };
        Ok(provider)
    }

    fn start_cli_run(&self, run: CliRunRequest) -> Result<(), String> {
        let spawned = match spawn_cli_process(&run) {
            Ok(spawned) => spawned,
            Err(error) => {
                self.inner.append_event_to_session(
                    &run.session_id,
                    AgentEventKind::Error,
                    None,
                    Some("CLI launch failed.".into()),
                    Some(error.clone()),
                );
                self.inner.append_status_to_session(
                    &run.session_id,
                    AgentSessionStatus::Failed,
                    &format!("CLI launch failed: {error}"),
                )?;
                return Err(error);
            }
        };

        {
            let mut processes = self
                .inner
                .processes
                .write()
                .expect("agent process lock poisoned");
            if processes.contains_key(&run.session_id) {
                return Err(format!(
                    "Agent session {} already has a running CLI process.",
                    run.session_id
                ));
            }
            processes.insert(
                run.session_id.clone(),
                ActiveProcess {
                    child: Arc::clone(&spawned.child),
                },
            );
        }

        self.inner.append_status_to_session(
            &run.session_id,
            AgentSessionStatus::Running,
            "CLI command is running.",
        )?;
        self.inner.append_event_to_session(
            &run.session_id,
            AgentEventKind::System,
            None,
            Some("CLI command started.".into()),
            Some(run.summary.clone()),
        );

        if let Some(stdout) = spawned.stdout {
            let inner = Arc::clone(&self.inner);
            let session_id = run.session_id.clone();
            thread::spawn(move || {
                read_cli_stream(
                    inner,
                    session_id,
                    run.adapter,
                    CliStreamSource::Stdout,
                    stdout,
                )
            });
        }

        if let Some(stderr) = spawned.stderr {
            let inner = Arc::clone(&self.inner);
            let session_id = run.session_id.clone();
            thread::spawn(move || {
                read_cli_stream(
                    inner,
                    session_id,
                    run.adapter,
                    CliStreamSource::Stderr,
                    stderr,
                )
            });
        }

        let inner = Arc::clone(&self.inner);
        let session_id = run.session_id.clone();
        let command_summary = run.summary;
        thread::spawn(move || {
            wait_for_cli_process(inner, session_id, spawned.child, command_summary)
        });

        Ok(())
    }

    fn start_provider_run(
        &self,
        session_id: &str,
        provider_kind: AgentProviderKind,
        input: String,
    ) -> Result<(), String> {
        match provider_kind {
            AgentProviderKind::Cli => {
                let run = self
                    .inner
                    .cli_provider
                    .prepare_run(&self.inner, session_id, input)?;
                self.start_cli_run(run)?;
            }
            AgentProviderKind::Api => {
                self.inner.api_provider.submit_input(
                    &self.inner.next_event_id,
                    &self.inner,
                    session_id,
                    input,
                )?;
            }
        }

        Ok(())
    }
}

fn ensure_provider_allowed(
    provider: &AgentProvider,
    policy: &AgentExecutionPolicy,
) -> Result<(), String> {
    match provider.kind {
        AgentProviderKind::Cli if !policy.allow_local_cli => {
            Err("Execution policy blocks local CLI runs for this session.".into())
        }
        AgentProviderKind::Api if !policy.allow_remote_api => {
            Err("Execution policy blocks remote API runs for this session.".into())
        }
        _ => Ok(()),
    }
}

fn requires_run_approval(record: &SessionRecord) -> bool {
    matches!(
        record.session.execution_policy.approval_policy,
        AgentApprovalPolicy::Manual
    )
}

fn queue_pending_approval(next_event_id: &AtomicU64, record: &mut SessionRecord, input: String) {
    let summary = match record.provider.kind {
        AgentProviderKind::Cli => format!("Launch local CLI inside `{}`.", record.session.cwd),
        AgentProviderKind::Api => {
            format!("Send prompt to remote API from `{}`.", record.session.cwd)
        }
    };
    let reason: String = match record.provider.kind {
        AgentProviderKind::Cli => {
            "This prompt will run a real local CLI command with repository access.".into()
        }
        AgentProviderKind::Api => {
            "This prompt will send prompt content to the configured remote API.".into()
        }
    };

    record.pending_input = Some(input.clone());
    record.session.pending_approval = Some(AgentPendingApproval {
        summary: summary.clone(),
        reason: reason.clone(),
        requested_at: now_timestamp(),
        input,
    });
    append_event(
        next_event_id,
        record,
        AgentEventKind::ApprovalRequired,
        None,
        Some("Run approval is required before execution can start.".into()),
        Some(summary),
    );
    append_status_event(
        next_event_id,
        record,
        AgentSessionStatus::AwaitingApproval,
        &reason,
    );
}

impl AgentServiceInner {
    fn current_envelope(&self, session_id: &str) -> Result<AgentSessionEnvelope, String> {
        let sessions = self.sessions.read().expect("agent sessions lock poisoned");
        let record = sessions
            .get(session_id)
            .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;

        Ok(AgentSessionEnvelope {
            session: record.session.clone(),
            events: record.events.clone(),
        })
    }

    fn append_event_to_session(
        &self,
        session_id: &str,
        kind: AgentEventKind,
        role: Option<&str>,
        text: Option<String>,
        detail: Option<String>,
    ) {
        let _ = self.with_session_mut(session_id, |record| {
            append_event(&self.next_event_id, record, kind, role, text, detail);
        });
    }

    fn append_status_to_session(
        &self,
        session_id: &str,
        status: AgentSessionStatus,
        detail: &str,
    ) -> Result<(), String> {
        self.with_session_mut(session_id, |record| {
            append_status_event(&self.next_event_id, record, status, detail);
        })
    }

    fn remember_cli_session_id(&self, session_id: &str, external_session_id: String) {
        let _ = self.with_session_mut(session_id, |record| {
            if let Some(cli_state) = record.cli_state.as_mut() {
                cli_state.external_session_id = Some(external_session_id);
            }
        });
    }

    fn session_status(&self, session_id: &str) -> Option<AgentSessionStatus> {
        self.sessions
            .read()
            .ok()
            .and_then(|sessions| sessions.get(session_id).map(|record| record.session.status))
    }

    fn with_session_mut<T>(
        &self,
        session_id: &str,
        update: impl FnOnce(&mut SessionRecord) -> T,
    ) -> Result<T, String> {
        let mut sessions = self.sessions.write().expect("agent sessions lock poisoned");
        let record = sessions
            .get_mut(session_id)
            .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;
        Ok(update(record))
    }
}

impl CliProvider {
    fn describe(&self) -> AgentProvider {
        let detected = detect_cli_command();
        let mut notes = vec![
            "CLI sessions run real local commands and stream their output into agent events.".into(),
            "Known adapters: `codex exec --json`, `claude -p --output-format stream-json`, plus a generic stdin/stdout fallback.".into(),
            "Pass `providerConfig.command` to target a specific CLI binary or add top-level flags.".into(),
        ];
        if let Some(command) = &detected {
            notes.push(format!("Detected local CLI command: {}", command.join(" ")));
        } else {
            notes.push("No known local agent CLI was detected on PATH.".into());
        }

        AgentProvider {
            id: "cli-local".into(),
            label: "Local CLI".into(),
            kind: AgentProviderKind::Cli,
            transport: AgentTransport::Stdio,
            available: detected.is_some(),
            default_model: None,
            command: detected.or_else(|| Some(vec!["codex".into()])),
            base_url: None,
            auth_env: None,
            notes,
        }
    }

    fn bootstrap(&self, next_event_id: &AtomicU64, record: &mut SessionRecord) {
        let command = record
            .provider_config
            .command
            .clone()
            .or_else(|| record.provider.command.clone())
            .unwrap_or_else(|| vec!["codex".into()]);

        record.provider_config.command = Some(command.clone());
        let Some(executable) = command.first() else {
            fail_session(
                next_event_id,
                record,
                "CLI provider needs a non-empty command vector.",
            );
            return;
        };

        let adapter = detect_cli_adapter(&command);
        record.cli_state = Some(CliSessionState {
            adapter,
            external_session_id: None,
        });

        if let Some(path) = resolve_executable(executable) {
            append_event(
                next_event_id,
                record,
                AgentEventKind::System,
                None,
                Some("CLI provider is ready.".into()),
                Some(format!(
                    "Resolved `{}` at {}. Adapter: {}.",
                    executable,
                    path.display(),
                    adapter.label()
                )),
            );
            append_status_event(
                next_event_id,
                record,
                AgentSessionStatus::WaitingInput,
                "Waiting for input to launch a CLI command.",
            );
        } else {
            fail_session(
                next_event_id,
                record,
                &format!(
                    "CLI executable `{}` was not found on PATH. Pass `providerConfig.command` or install the binary.",
                    executable
                ),
            );
        }
    }

    fn test(
        &self,
        provider: AgentProvider,
        config: AgentSessionProviderConfig,
        model: Option<&str>,
    ) -> Result<AgentProviderTestResult, String> {
        let command = config
            .command
            .or(provider.command)
            .unwrap_or_else(|| vec!["codex".into()]);
        let Some(executable) = command.first() else {
            return Err("CLI provider needs a non-empty command vector.".into());
        };

        let checked_at = now_timestamp();
        if let Some(path) = resolve_executable(executable) {
            Ok(AgentProviderTestResult {
                provider_id: provider.id,
                ok: true,
                checked_at,
                summary: format!("CLI provider is ready via `{}`.", executable),
                detail: Some(format!(
                    "Resolved `{}` at {}. Adapter: {}. Model override: {}.",
                    executable,
                    path.display(),
                    detect_cli_adapter(&command).label(),
                    model.unwrap_or("default")
                )),
            })
        } else {
            Ok(AgentProviderTestResult {
                provider_id: provider.id,
                ok: false,
                checked_at,
                summary: format!("CLI executable `{}` was not found.", executable),
                detail: Some(
                    "Install the CLI binary or set providerConfig.command to an executable path."
                        .into(),
                ),
            })
        }
    }

    fn prepare_run(
        &self,
        inner: &AgentServiceInner,
        session_id: &str,
        input: String,
    ) -> Result<CliRunRequest, String> {
        let sessions = inner.sessions.read().expect("agent sessions lock poisoned");
        let record = sessions
            .get(session_id)
            .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;

        if record.cli_state.is_none() {
            return Err(format!(
                "CLI session {} is not ready because provider bootstrap failed.",
                record.session.id
            ));
        }

        let command = record
            .provider_config
            .command
            .clone()
            .or_else(|| record.provider.command.clone())
            .unwrap_or_else(|| vec!["codex".into()]);
        build_cli_run_request(record, command, input)
    }
}

impl ApiProvider {
    fn describe(&self) -> AgentProvider {
        let default_base_url = env::var("OMNITERM_API_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".into());
        let default_auth_env =
            env::var("OMNITERM_API_KEY_ENV").unwrap_or_else(|_| "OPENAI_API_KEY".into());

        AgentProvider {
            id: "api-remote".into(),
            label: "Remote API".into(),
            kind: AgentProviderKind::Api,
            transport: AgentTransport::Http,
            available: true,
            default_model: Some(
                env::var("OMNITERM_API_MODEL").unwrap_or_else(|_| "gpt-5.1".into()),
            ),
            command: None,
            base_url: Some(default_base_url),
            auth_env: Some(default_auth_env),
            notes: vec![
                "API sessions call OpenAI-compatible `/chat/completions` endpoints.".into(),
                "Pass `providerConfig.baseUrl`, `providerConfig.authEnv`, or `providerConfig.apiKey` to customize the target endpoint and auth.".into(),
            ],
        }
    }

    fn bootstrap(&self, next_event_id: &AtomicU64, record: &mut SessionRecord) {
        let base_url = resolve_api_base_url(&record.provider_config, &record.provider)
            .unwrap_or_else(|| "https://api.openai.com/v1".into());
        let auth_env = resolve_api_auth_env(&record.provider_config, &record.provider)
            .unwrap_or_else(|| "OPENAI_API_KEY".into());
        record.provider_config.base_url = Some(base_url.clone());
        record.provider_config.auth_env = Some(auth_env.clone());

        let auth_status = match resolve_api_token(&record.provider_config, &record.provider) {
            Ok(_) if record.provider_config.api_key.is_some() => "direct key is set".into(),
            Ok(_) => format!("auth env `{auth_env}` is set"),
            Err(_) => format!("auth env `{auth_env}` is not set"),
        };
        append_event(
            next_event_id,
            record,
            AgentEventKind::System,
            None,
            Some("API provider is ready.".into()),
            Some(format!(
                "Configured endpoint `{base_url}` with model `{}`. {}.",
                record
                    .session
                    .model
                    .clone()
                    .unwrap_or_else(|| "unspecified".into()),
                auth_status
            )),
        );
        append_status_event(
            next_event_id,
            record,
            AgentSessionStatus::WaitingInput,
            "Waiting for input to call the remote API.",
        );
    }

    fn test(
        &self,
        provider: AgentProvider,
        config: AgentSessionProviderConfig,
        model: Option<&str>,
    ) -> Result<AgentProviderTestResult, String> {
        let checked_at = now_timestamp();
        let base_url = resolve_api_base_url(&config, &provider)
            .unwrap_or_else(|| "https://api.openai.com/v1".into());
        let auth_env =
            resolve_api_auth_env(&config, &provider).unwrap_or_else(|| "OPENAI_API_KEY".into());
        let token = match resolve_api_token(&config, &provider) {
            Ok(token) => token,
            Err(error) => {
                return Ok(AgentProviderTestResult {
                    provider_id: provider.id,
                    ok: false,
                    checked_at,
                    summary: "API provider is missing credentials.".into(),
                    detail: Some(error),
                });
            }
        };
        let models_url = format!("{}/models", normalize_api_base_url(&base_url));

        match ureq::get(&models_url)
            .set("authorization", &format!("Bearer {token}"))
            .set("accept", "application/json")
            .call()
        {
            Ok(response) => Ok(AgentProviderTestResult {
                provider_id: provider.id,
                ok: true,
                checked_at,
                summary: format!("API provider reached `{models_url}`."),
                detail: Some(format!(
                    "HTTP {}. Model override: {}. Auth source: {}.",
                    response.status(),
                    model.unwrap_or("default"),
                    if config
                        .api_key
                        .as_ref()
                        .is_some_and(|key| !key.trim().is_empty())
                    {
                        "direct key"
                    } else {
                        auth_env.as_str()
                    }
                )),
            }),
            Err(error) => Ok(AgentProviderTestResult {
                provider_id: provider.id,
                ok: false,
                checked_at,
                summary: "API provider connectivity test failed.".into(),
                detail: Some(format_ureq_error(error)),
            }),
        }
    }

    fn submit_input(
        &self,
        _next_event_id: &AtomicU64,
        inner: &Arc<AgentServiceInner>,
        session_id: &str,
        _input: String,
    ) -> Result<(), String> {
        let run = self.prepare_run(inner, session_id)?;
        inner.append_status_to_session(
            session_id,
            AgentSessionStatus::Running,
            "Remote API request is running.",
        )?;
        inner.append_event_to_session(
            session_id,
            AgentEventKind::System,
            None,
            Some("Remote API request started.".into()),
            Some(run.summary.clone()),
        );

        let inner = Arc::clone(inner);
        thread::spawn(move || run_api_request(inner, run));
        Ok(())
    }

    fn prepare_run(
        &self,
        inner: &Arc<AgentServiceInner>,
        session_id: &str,
    ) -> Result<ApiRunRequest, String> {
        let sessions = inner.sessions.read().expect("agent sessions lock poisoned");
        let record = sessions
            .get(session_id)
            .ok_or_else(|| format!("Unknown agent session: {session_id}"))?;
        let base_url = resolve_api_base_url(&record.provider_config, &record.provider)
            .unwrap_or_else(|| "https://api.openai.com/v1".into());
        let api_key = resolve_api_token(&record.provider_config, &record.provider)?;
        let model = record
            .session
            .model
            .clone()
            .or_else(|| record.provider.default_model.clone())
            .unwrap_or_else(|| "gpt-5.1".into());
        let request_url = format!("{}/chat/completions", normalize_api_base_url(&base_url));
        let request_summary_url = request_url.clone();
        let messages = collect_api_messages(record);

        Ok(ApiRunRequest {
            session_id: record.session.id.clone(),
            request_url,
            model: model.clone(),
            api_key,
            messages,
            summary: format!(
                "POST {} with model `{}` and {} previous messages.",
                request_summary_url,
                model,
                record
                    .events
                    .iter()
                    .filter(|event| matches!(
                        event.kind,
                        AgentEventKind::Input | AgentEventKind::Message
                    ))
                    .count()
            ),
        })
    }
}

fn resolve_api_base_url(
    config: &AgentSessionProviderConfig,
    provider: &AgentProvider,
) -> Option<String> {
    config
        .base_url
        .clone()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| provider.base_url.clone())
}

fn resolve_api_auth_env(
    config: &AgentSessionProviderConfig,
    provider: &AgentProvider,
) -> Option<String> {
    config
        .auth_env
        .clone()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| provider.auth_env.clone())
}

fn resolve_api_token(
    config: &AgentSessionProviderConfig,
    provider: &AgentProvider,
) -> Result<String, String> {
    if let Some(api_key) = config
        .api_key
        .clone()
        .filter(|value| !value.trim().is_empty())
    {
        return Ok(api_key);
    }

    let auth_env =
        resolve_api_auth_env(config, provider).unwrap_or_else(|| "OPENAI_API_KEY".into());
    env::var(&auth_env).map_err(|_| {
        format!("No API key is configured. Set `providerConfig.apiKey` or export `{auth_env}`.")
    })
}

fn normalize_api_base_url(base_url: &str) -> String {
    base_url.trim_end_matches('/').to_string()
}

fn collect_api_messages(record: &SessionRecord) -> Vec<ApiMessage> {
    record
        .events
        .iter()
        .filter_map(|event| match event.kind {
            AgentEventKind::Input => event.text.as_ref().map(|text| ApiMessage {
                role: "user".into(),
                content: text.clone(),
            }),
            AgentEventKind::Message => {
                let role = event.role.as_deref().unwrap_or("assistant");
                event.text.as_ref().map(|text| ApiMessage {
                    role: role.into(),
                    content: text.clone(),
                })
            }
            _ => None,
        })
        .collect()
}

fn run_api_request(inner: Arc<AgentServiceInner>, run: ApiRunRequest) {
    let payload = json!({
        "model": run.model,
        "messages": run.messages.iter().map(|message| {
            json!({
                "role": message.role,
                "content": message.content,
            })
        }).collect::<Vec<_>>(),
    });

    let result = ureq::post(&run.request_url)
        .set("authorization", &format!("Bearer {}", run.api_key))
        .set("content-type", "application/json")
        .set("accept", "application/json")
        .send_json(payload);

    if matches!(
        inner.session_status(&run.session_id),
        Some(AgentSessionStatus::Cancelled)
    ) {
        return;
    }

    match result {
        Ok(response) => {
            let body: Value = match response.into_json() {
                Ok(body) => body,
                Err(error) => {
                    inner.append_event_to_session(
                        &run.session_id,
                        AgentEventKind::Error,
                        None,
                        Some("Failed to decode API response.".into()),
                        Some(error.to_string()),
                    );
                    let _ = inner.append_status_to_session(
                        &run.session_id,
                        AgentSessionStatus::Failed,
                        "Remote API returned an invalid JSON payload.",
                    );
                    return;
                }
            };

            let assistant_text = extract_api_message_text(&body)
                .unwrap_or_else(|| "Remote API returned a response without assistant text.".into());
            inner.append_event_to_session(
                &run.session_id,
                AgentEventKind::Message,
                Some("assistant"),
                Some(assistant_text),
                Some(format!("Response received from `{}`.", run.request_url)),
            );
            let _ = inner.append_status_to_session(
                &run.session_id,
                AgentSessionStatus::WaitingInput,
                "Remote API request completed.",
            );
        }
        Err(error) => {
            let detail = format_ureq_error(error);
            inner.append_event_to_session(
                &run.session_id,
                AgentEventKind::Error,
                None,
                Some("Remote API request failed.".into()),
                Some(detail.clone()),
            );
            let _ = inner.append_status_to_session(
                &run.session_id,
                AgentSessionStatus::Failed,
                &format!("Remote API request failed: {detail}"),
            );
        }
    }
}

fn extract_api_message_text(body: &Value) -> Option<String> {
    if let Some(text) = body
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
    {
        return Some(text.into());
    }

    if let Some(parts) = body
        .pointer("/choices/0/message/content")
        .and_then(Value::as_array)
    {
        let text = parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .or_else(|| part.get("content").and_then(Value::as_str))
            })
            .collect::<Vec<_>>()
            .join("");
        if !text.is_empty() {
            return Some(text);
        }
    }

    if let Some(text) = body.get("output_text").and_then(Value::as_str) {
        return Some(text.into());
    }

    if let Some(parts) = body.pointer("/output/0/content").and_then(Value::as_array) {
        let text = parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .or_else(|| part.pointer("/text/value").and_then(Value::as_str))
            })
            .collect::<Vec<_>>()
            .join("");
        if !text.is_empty() {
            return Some(text);
        }
    }

    None
}

fn format_ureq_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(status, response) => {
            let body = response
                .into_string()
                .unwrap_or_else(|_| "unable to read error body".into());
            format!("HTTP {status}: {body}")
        }
        ureq::Error::Transport(error) => error.to_string(),
    }
}

fn append_status_event(
    next_event_id: &AtomicU64,
    record: &mut SessionRecord,
    status: AgentSessionStatus,
    detail: &str,
) {
    record.session.status = status;
    if matches!(status, AgentSessionStatus::Failed) {
        record.session.last_error = Some(detail.into());
    } else if !matches!(status, AgentSessionStatus::Cancelled) {
        record.session.last_error = None;
    }

    append_event(
        next_event_id,
        record,
        AgentEventKind::Status,
        None,
        Some(status_label(status).into()),
        Some(detail.into()),
    );
}

fn fail_session(next_event_id: &AtomicU64, record: &mut SessionRecord, detail: &str) {
    append_event(
        next_event_id,
        record,
        AgentEventKind::Error,
        None,
        Some("Provider bootstrap failed.".into()),
        Some(detail.into()),
    );
    append_status_event(next_event_id, record, AgentSessionStatus::Failed, detail);
}

fn append_event(
    next_event_id: &AtomicU64,
    record: &mut SessionRecord,
    kind: AgentEventKind,
    role: Option<&str>,
    text: Option<String>,
    detail: Option<String>,
) {
    let event = AgentEvent {
        id: next_event_id.fetch_add(1, Ordering::Relaxed) + 1,
        session_id: record.session.id.clone(),
        kind,
        created_at: now_timestamp(),
        role: role.map(ToOwned::to_owned),
        text,
        detail,
    };
    record.session.updated_at = event.created_at.clone();
    record.events.push(event);
}

fn build_cli_run_request(
    record: &SessionRecord,
    command: Vec<String>,
    input: String,
) -> Result<CliRunRequest, String> {
    let Some(program) = command.first().cloned() else {
        return Err("CLI provider needs a non-empty command vector.".into());
    };

    let adapter = record
        .cli_state
        .as_ref()
        .map(|state| state.adapter)
        .unwrap_or_else(|| detect_cli_adapter(&command));
    let base_args = command.iter().skip(1).cloned().collect::<Vec<_>>();
    let cwd = PathBuf::from(&record.session.cwd);
    let resume_id = record
        .cli_state
        .as_ref()
        .and_then(|state| state.external_session_id.clone());

    match adapter {
        CliAdapterKind::CodexExecJson => {
            let mut args = base_args;
            args.push("exec".into());
            let resuming = resume_id.is_some();
            if resuming {
                args.push("resume".into());
            }
            args.push("--json".into());
            if !resuming {
                args.push("--color".into());
                args.push("never".into());
            }
            args.push("--skip-git-repo-check".into());
            if let Some(model) = &record.session.model {
                args.push("-m".into());
                args.push(model.clone());
            }
            if let Some(resume_id) = resume_id.clone() {
                args.push(resume_id.clone());
                args.push("-".into());
                Ok(CliRunRequest {
                    session_id: record.session.id.clone(),
                    adapter,
                    program,
                    args,
                    cwd,
                    stdin: Some(input),
                    summary: format!(
                        "Resuming `codex exec` session {} inside `{}`.",
                        resume_id, record.session.cwd
                    ),
                })
            } else {
                args.push("-".into());
                Ok(CliRunRequest {
                    session_id: record.session.id.clone(),
                    adapter,
                    program,
                    args,
                    cwd,
                    stdin: Some(input),
                    summary: format!("Running `codex exec` inside `{}`.", record.session.cwd),
                })
            }
        }
        CliAdapterKind::ClaudePrintStreamJson => {
            let mut args = base_args;
            args.push("-p".into());
            args.push("--output-format".into());
            args.push("stream-json".into());
            args.push("--input-format".into());
            args.push("text".into());
            args.push("--include-partial-messages".into());
            if let Some(model) = &record.session.model {
                args.push("--model".into());
                args.push(model.clone());
            }
            if let Some(resume_id) = resume_id.clone() {
                args.push("--resume".into());
                args.push(resume_id.clone());
            }
            args.push(input.clone());
            Ok(CliRunRequest {
                session_id: record.session.id.clone(),
                adapter,
                program,
                args,
                cwd,
                stdin: None,
                summary: if let Some(resume_id) = resume_id {
                    format!(
                        "Running `claude --resume {}` inside `{}`.",
                        resume_id, record.session.cwd
                    )
                } else {
                    format!("Running `claude -p` inside `{}`.", record.session.cwd)
                },
            })
        }
        CliAdapterKind::GenericStdio => Ok(CliRunRequest {
            session_id: record.session.id.clone(),
            adapter,
            program,
            args: base_args,
            cwd,
            stdin: Some(input),
            summary: format!(
                "Running `{}` inside `{}`.",
                command.join(" "),
                record.session.cwd
            ),
        }),
    }
}

fn spawn_cli_process(run: &CliRunRequest) -> Result<SpawnedCliProcess, String> {
    let mut command = Command::new(&run.program);
    command
        .args(&run.args)
        .current_dir(&run.cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if run.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });

    let mut child = command.spawn().map_err(|error| {
        format!(
            "Failed to launch `{}` in `{}`: {error}",
            run.program,
            run.cwd.display()
        )
    })?;

    if let Some(stdin_payload) = &run.stdin {
        let Some(mut stdin) = child.stdin.take() else {
            return Err(format!("Failed to open stdin for `{}`.", run.program));
        };
        stdin
            .write_all(stdin_payload.as_bytes())
            .and_then(|_| stdin.flush())
            .map_err(|error| format!("Failed to send prompt to `{}`: {error}", run.program))?;
    }

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    Ok(SpawnedCliProcess {
        child: Arc::new(Mutex::new(Some(child))),
        stdout,
        stderr,
    })
}

fn read_cli_stream<T>(
    inner: Arc<AgentServiceInner>,
    session_id: String,
    adapter: CliAdapterKind,
    source: CliStreamSource,
    stream: T,
) where
    T: std::io::Read + Send + 'static,
{
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        match line {
            Ok(line) => handle_cli_output_line(&inner, &session_id, adapter, source, line),
            Err(error) => {
                inner.append_event_to_session(
                    &session_id,
                    AgentEventKind::System,
                    None,
                    Some("CLI stream reader stopped.".into()),
                    Some(error.to_string()),
                );
                break;
            }
        }
    }
}

fn wait_for_cli_process(
    inner: Arc<AgentServiceInner>,
    session_id: String,
    child: Arc<Mutex<Option<Child>>>,
    command_summary: String,
) {
    let exit_status = child
        .lock()
        .expect("agent process child lock poisoned")
        .take()
        .map(|mut child| child.wait());

    inner
        .processes
        .write()
        .expect("agent process lock poisoned")
        .remove(&session_id);

    let result = exit_status.unwrap_or_else(|| {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "CLI process handle was already consumed.",
        ))
    });

    match result {
        Ok(status) if status.success() => {
            let current_status = inner
                .sessions
                .read()
                .expect("agent sessions lock poisoned")
                .get(&session_id)
                .map(|record| record.session.status);

            if matches!(current_status, Some(AgentSessionStatus::Cancelled)) {
                inner.append_event_to_session(
                    &session_id,
                    AgentEventKind::System,
                    None,
                    Some("CLI process exited after cancellation.".into()),
                    Some(command_summary),
                );
            } else {
                let _ = inner.append_status_to_session(
                    &session_id,
                    AgentSessionStatus::WaitingInput,
                    "CLI command finished. Session is ready for another prompt.",
                );
            }
        }
        Ok(status) => {
            let current_status = inner
                .sessions
                .read()
                .expect("agent sessions lock poisoned")
                .get(&session_id)
                .map(|record| record.session.status);

            if matches!(current_status, Some(AgentSessionStatus::Cancelled)) {
                inner.append_event_to_session(
                    &session_id,
                    AgentEventKind::System,
                    None,
                    Some("CLI process stopped after cancellation.".into()),
                    Some(format!("{command_summary} Exit status: {status}")),
                );
            } else {
                inner.append_event_to_session(
                    &session_id,
                    AgentEventKind::Error,
                    None,
                    Some("CLI command exited with a non-zero status.".into()),
                    Some(format!("{command_summary} Exit status: {status}")),
                );
                let _ = inner.append_status_to_session(
                    &session_id,
                    AgentSessionStatus::Failed,
                    &format!("CLI command failed with exit status {status}."),
                );
            }
        }
        Err(error) => {
            inner.append_event_to_session(
                &session_id,
                AgentEventKind::Error,
                None,
                Some("Failed while waiting for the CLI process.".into()),
                Some(error.to_string()),
            );
            let _ = inner.append_status_to_session(
                &session_id,
                AgentSessionStatus::Failed,
                &format!("CLI process wait failed: {error}"),
            );
        }
    }
}

fn handle_cli_output_line(
    inner: &AgentServiceInner,
    session_id: &str,
    adapter: CliAdapterKind,
    source: CliStreamSource,
    line: String,
) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return;
    }

    match source {
        CliStreamSource::Stderr => {
            inner.append_event_to_session(
                session_id,
                AgentEventKind::System,
                None,
                Some(trimmed.to_string()),
                Some("stderr".into()),
            );
        }
        CliStreamSource::Stdout => match adapter {
            CliAdapterKind::CodexExecJson => handle_codex_json_line(inner, session_id, trimmed),
            CliAdapterKind::ClaudePrintStreamJson => {
                handle_claude_json_line(inner, session_id, trimmed)
            }
            CliAdapterKind::GenericStdio => {
                inner.append_event_to_session(
                    session_id,
                    AgentEventKind::Message,
                    Some("assistant"),
                    Some(trimmed.to_string()),
                    None,
                );
            }
        },
    }
}

fn handle_codex_json_line(inner: &AgentServiceInner, session_id: &str, line: &str) {
    let value = match serde_json::from_str::<Value>(line) {
        Ok(value) => value,
        Err(_) => {
            inner.append_event_to_session(
                session_id,
                AgentEventKind::System,
                None,
                Some(line.to_string()),
                Some("raw codex stdout".into()),
            );
            return;
        }
    };

    let event_type = value
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("unknown");

    match event_type {
        "thread.started" => {
            if let Some(thread_id) = value.get("thread_id").and_then(Value::as_str) {
                inner.remember_cli_session_id(session_id, thread_id.to_string());
                inner.append_event_to_session(
                    session_id,
                    AgentEventKind::System,
                    None,
                    Some("Codex thread attached.".into()),
                    Some(format!("threadId={thread_id}")),
                );
            }
        }
        "item.completed" => {
            if let Some(item) = value.get("item") {
                let item_type = item.get("type").and_then(Value::as_str).unwrap_or("item");
                match item_type {
                    "agent_message" => {
                        if let Some(text) = item
                            .get("text")
                            .and_then(Value::as_str)
                            .map(ToOwned::to_owned)
                            .or_else(|| extract_text_from_json(item))
                        {
                            inner.append_event_to_session(
                                session_id,
                                AgentEventKind::Message,
                                Some("assistant"),
                                Some(text),
                                None,
                            );
                        }
                    }
                    "reasoning" => {}
                    _ => {
                        inner.append_event_to_session(
                            session_id,
                            AgentEventKind::System,
                            None,
                            Some(format!("Codex completed `{item_type}`.")),
                            None,
                        );
                    }
                }
            }
        }
        "turn.completed" => {
            inner.append_event_to_session(
                session_id,
                AgentEventKind::System,
                None,
                Some("Codex turn completed.".into()),
                codex_usage_summary(&value),
            );
        }
        "error" => {
            inner.append_event_to_session(
                session_id,
                AgentEventKind::Error,
                None,
                Some("Codex emitted an error event.".into()),
                summarize_json_detail(&value),
            );
        }
        _ => {}
    }
}

fn handle_claude_json_line(inner: &AgentServiceInner, session_id: &str, line: &str) {
    let value = match serde_json::from_str::<Value>(line) {
        Ok(value) => value,
        Err(_) => {
            inner.append_event_to_session(
                session_id,
                AgentEventKind::System,
                None,
                Some(line.to_string()),
                Some("raw claude stdout".into()),
            );
            return;
        }
    };

    if let Some(session_ref) = value
        .get("session_id")
        .and_then(Value::as_str)
        .or_else(|| value.get("sessionId").and_then(Value::as_str))
    {
        inner.remember_cli_session_id(session_id, session_ref.to_string());
    }

    if let Some(error) = value
        .get("error")
        .and_then(extract_text_from_json)
        .or_else(|| {
            value
                .get("error")
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
        })
    {
        inner.append_event_to_session(
            session_id,
            AgentEventKind::Error,
            None,
            Some("Claude emitted an error event.".into()),
            Some(error),
        );
        return;
    }

    let event_type = value
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("message");

    match event_type {
        "message_start"
        | "content_block_start"
        | "message_delta"
        | "content_block_delta"
        | "message_stop" => {
            if let Some(text) = extract_text_from_json(&value) {
                inner.append_event_to_session(
                    session_id,
                    AgentEventKind::Message,
                    Some("assistant"),
                    Some(text),
                    Some(format!("claude:{event_type}")),
                );
            }
        }
        "result" => {
            let text = extract_text_from_json(&value).unwrap_or_else(|| "Claude result".into());
            inner.append_event_to_session(
                session_id,
                AgentEventKind::Message,
                Some("assistant"),
                Some(text),
                summarize_json_detail(&value),
            );
        }
        _ => {
            if let Some(text) = extract_text_from_json(&value) {
                inner.append_event_to_session(
                    session_id,
                    AgentEventKind::System,
                    None,
                    Some(text),
                    Some(format!("claude:{event_type}")),
                );
            }
        }
    }
}

fn codex_usage_summary(value: &Value) -> Option<String> {
    let usage = value.get("usage")?;
    let input = usage
        .get("input_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let cached = usage
        .get("cached_input_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let output = usage
        .get("output_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    Some(format!(
        "inputTokens={input}, cachedInputTokens={cached}, outputTokens={output}"
    ))
}

fn summarize_json_detail(value: &Value) -> Option<String> {
    let compact = serde_json::to_string(value).ok()?;
    Some(truncate_text(&compact, 400))
}

fn extract_text_from_json(value: &Value) -> Option<String> {
    let mut fragments = Vec::new();
    collect_text_fragments(value, &mut fragments);
    let text = fragments
        .into_iter()
        .map(|fragment| fragment.trim().to_string())
        .filter(|fragment| !fragment.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if text.is_empty() {
        None
    } else {
        Some(truncate_text(&text, 800))
    }
}

fn collect_text_fragments(value: &Value, fragments: &mut Vec<String>) {
    match value {
        Value::String(text) => fragments.push(text.clone()),
        Value::Array(items) => {
            for item in items {
                collect_text_fragments(item, fragments);
            }
        }
        Value::Object(map) => {
            for key in ["text", "delta", "completion", "result", "message"] {
                if let Some(value) = map.get(key) {
                    collect_text_fragments(value, fragments);
                }
            }
            if let Some(content) = map.get("content") {
                collect_text_fragments(content, fragments);
            }
        }
        _ => {}
    }
}

fn truncate_text(text: &str, max_len: usize) -> String {
    let mut chars = text.chars();
    let truncated = chars.by_ref().take(max_len).collect::<String>();
    if chars.next().is_some() {
        format!("{truncated}...")
    } else {
        truncated
    }
}

fn resolve_cwd(raw: Option<&str>) -> Result<PathBuf, String> {
    let cwd = if let Some(raw) = raw {
        PathBuf::from(raw)
    } else {
        env::current_dir().map_err(|error| error.to_string())?
    };

    if cwd.is_dir() {
        Ok(cwd)
    } else {
        Err(format!(
            "Working directory does not exist: {}",
            cwd.display()
        ))
    }
}

fn summarize_prompt(prompt: &str) -> String {
    let first_line = prompt.lines().next().unwrap_or("Agent session").trim();
    let mut summary = first_line.chars().take(48).collect::<String>();
    if first_line.chars().count() > 48 {
        summary.push('…');
    }
    if summary.is_empty() {
        "Agent session".into()
    } else {
        summary
    }
}

fn now_timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}

fn status_label(status: AgentSessionStatus) -> &'static str {
    match status {
        AgentSessionStatus::Queued => "queued",
        AgentSessionStatus::Ready => "ready",
        AgentSessionStatus::AwaitingApproval => "awaitingApproval",
        AgentSessionStatus::Running => "running",
        AgentSessionStatus::WaitingInput => "waitingInput",
        AgentSessionStatus::Completed => "completed",
        AgentSessionStatus::Failed => "failed",
        AgentSessionStatus::Cancelled => "cancelled",
    }
}

fn detect_cli_command() -> Option<Vec<String>> {
    ["codex", "claude"]
        .iter()
        .find(|candidate| resolve_executable(candidate).is_some())
        .map(|candidate| vec![(*candidate).to_string()])
}

fn detect_cli_adapter(command: &[String]) -> CliAdapterKind {
    let Some(program) = command.first() else {
        return CliAdapterKind::GenericStdio;
    };
    let name = Path::new(program)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(program)
        .to_ascii_lowercase();

    match name.as_str() {
        "codex" => CliAdapterKind::CodexExecJson,
        "claude" => CliAdapterKind::ClaudePrintStreamJson,
        _ => CliAdapterKind::GenericStdio,
    }
}

fn resolve_executable(program: &str) -> Option<PathBuf> {
    if program.contains(std::path::MAIN_SEPARATOR) {
        let path = PathBuf::from(program);
        return path.is_file().then_some(path);
    }

    let path_var = env::var_os("PATH")?;
    env::split_paths(&path_var)
        .map(|entry| entry.join(program))
        .find(|candidate| is_executable(candidate))
}

fn is_executable(path: &Path) -> bool {
    path.is_file()
}

impl CliAdapterKind {
    fn label(self) -> &'static str {
        match self {
            CliAdapterKind::CodexExecJson => "codex-exec-json",
            CliAdapterKind::ClaudePrintStreamJson => "claude-print-stream-json",
            CliAdapterKind::GenericStdio => "generic-stdio",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;
    use tempfile::tempdir;

    fn api_request(cwd: &Path, prompt: &str, base_url: String) -> CreateAgentSessionRequest {
        CreateAgentSessionRequest {
            provider_id: "api-remote".into(),
            prompt: prompt.into(),
            title: None,
            cwd: Some(cwd.display().to_string()),
            model: Some("gpt-test".into()),
            provider_config: Some(AgentSessionProviderConfig {
                command: None,
                base_url: Some(base_url),
                auth_env: Some("OMNITERM_TEST_TOKEN".into()),
                api_key: Some("test-key".into()),
            }),
            execution_policy: None,
        }
    }

    fn manual_approval_policy() -> AgentExecutionPolicy {
        AgentExecutionPolicy {
            approval_policy: AgentApprovalPolicy::Manual,
            allow_local_cli: true,
            allow_remote_api: true,
        }
    }

    fn spawn_mock_http_server(path: &str, body: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let address = listener.local_addr().expect("mock server address");
        let expected_path = path.to_string();
        let response_body = body.to_string();

        thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept mock request");
            let request = read_mock_http_request(&mut stream);
            assert!(
                request.contains(&format!(" {expected_path} HTTP/1.1"))
                    || request.contains(&format!(" {expected_path} HTTP/1.0"))
            );

            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                response_body.len(),
                response_body
            );
            stream
                .write_all(response.as_bytes())
                .expect("write mock response");
            stream.flush().expect("flush mock response");
        });

        format!("http://{address}/v1")
    }

    fn read_mock_http_request(stream: &mut std::net::TcpStream) -> String {
        let mut buffer = Vec::new();
        let mut chunk = [0_u8; 1024];
        let mut header_end = None;
        let mut content_length = 0_usize;

        loop {
            let bytes = stream.read(&mut chunk).expect("read mock request");
            if bytes == 0 {
                break;
            }
            buffer.extend_from_slice(&chunk[..bytes]);

            if header_end.is_none() {
                if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
                    let end = position + 4;
                    header_end = Some(end);
                    let headers = String::from_utf8_lossy(&buffer[..position]);
                    content_length = headers
                        .lines()
                        .find_map(|line| {
                            let lower = line.to_ascii_lowercase();
                            lower
                                .strip_prefix("content-length:")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                }
            }

            if let Some(end) = header_end {
                if buffer.len() >= end + content_length {
                    break;
                }
            }
        }

        String::from_utf8_lossy(&buffer).into_owned()
    }

    fn wait_for_status(
        service: &AgentService,
        session_id: &str,
        target: AgentSessionStatus,
    ) -> AgentSessionEnvelope {
        for _ in 0..80 {
            let envelope = service.get_session(session_id).expect("get session");
            if envelope.session.status == target {
                return envelope;
            }
            thread::sleep(Duration::from_millis(25));
        }

        service.get_session(session_id).expect("get final session")
    }

    #[test]
    fn create_api_session_bootstraps_waiting_input() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();

        let envelope = service
            .create_session(api_request(
                tempdir.path(),
                "",
                "https://example.invalid/v1".into(),
            ))
            .expect("create session");

        assert_eq!(envelope.session.provider_id, "api-remote");
        assert_eq!(envelope.session.status, AgentSessionStatus::WaitingInput);
        assert_eq!(envelope.session.model.as_deref(), Some("gpt-test"));
        assert_eq!(envelope.session.cwd, tempdir.path().display().to_string());
        assert_eq!(envelope.session.title, "Agent session");

        assert!(envelope.events.iter().any(|event| {
            event.kind == AgentEventKind::System
                && event.text.as_deref() == Some("API provider is ready.")
                && event
                    .detail
                    .as_deref()
                    .is_some_and(|detail| detail.contains("https://example.invalid/v1"))
        }));
        assert!(envelope.events.iter().any(|event| {
            event.kind == AgentEventKind::Status
                && event.text.as_deref() == Some("waitingInput")
                && event.detail.as_deref() == Some("Waiting for input to call the remote API.")
        }));
    }

    #[test]
    fn submit_input_to_api_session_records_assistant_message_and_returns_waiting_input() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let base_url = spawn_mock_http_server(
            "/v1/chat/completions",
            r#"{"choices":[{"message":{"content":"Ship the fix after review."}}]}"#,
        );
        let session = service
            .create_session(api_request(tempdir.path(), "", base_url))
            .expect("create session");

        service
            .submit_input(
                &session.session.id,
                AgentSessionInputRequest {
                    text: "summarize the failing job".into(),
                },
            )
            .expect("submit input");
        let envelope = wait_for_status(
            &service,
            &session.session.id,
            AgentSessionStatus::WaitingInput,
        );

        let events = service
            .get_events(&session.session.id, None)
            .expect("get events")
            .events;

        assert!(events.iter().any(|event| {
            event.kind == AgentEventKind::Status
                && event.text.as_deref() == Some("running")
                && event.detail.as_deref() == Some("Remote API request is running.")
        }));
        assert!(events.iter().any(|event| {
            event.kind == AgentEventKind::Message
                && event.role.as_deref() == Some("assistant")
                && event.text.as_deref() == Some("Ship the fix after review.")
        }));
        assert!(events.iter().any(|event| {
            event.kind == AgentEventKind::Status
                && event.text.as_deref() == Some("waitingInput")
                && event.detail.as_deref() == Some("Remote API request completed.")
        }));
        assert_eq!(envelope.session.status, AgentSessionStatus::WaitingInput);
    }

    #[test]
    fn submit_input_to_api_session_waits_for_approval_when_required() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let mut request = api_request(tempdir.path(), "", "https://example.invalid/v1".into());
        request.execution_policy = Some(manual_approval_policy());
        let session = service.create_session(request).expect("create session");

        let envelope = service
            .submit_input(
                &session.session.id,
                AgentSessionInputRequest {
                    text: "run approval first".into(),
                },
            )
            .expect("submit input");

        assert_eq!(
            envelope.session.status,
            AgentSessionStatus::AwaitingApproval
        );
        assert_eq!(
            envelope
                .session
                .pending_approval
                .as_ref()
                .map(|pending| pending.input.as_str()),
            Some("run approval first")
        );
        assert!(envelope
            .events
            .iter()
            .any(|event| event.kind == AgentEventKind::ApprovalRequired));
    }

    #[test]
    fn approving_pending_api_input_runs_the_request() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let base_url = spawn_mock_http_server(
            "/v1/chat/completions",
            r#"{"choices":[{"message":{"content":"approved execution finished"}}]}"#,
        );
        let mut request = api_request(tempdir.path(), "", base_url);
        request.execution_policy = Some(manual_approval_policy());
        let session = service.create_session(request).expect("create session");

        service
            .submit_input(
                &session.session.id,
                AgentSessionInputRequest {
                    text: "wait for approval".into(),
                },
            )
            .expect("submit input");

        service
            .resolve_approval(
                &session.session.id,
                AgentSessionApprovalRequest { approved: true },
            )
            .expect("approve input");

        let envelope = wait_for_status(
            &service,
            &session.session.id,
            AgentSessionStatus::WaitingInput,
        );
        assert!(envelope.session.pending_approval.is_none());
        assert!(envelope.events.iter().any(|event| {
            event.kind == AgentEventKind::Message
                && event.text.as_deref() == Some("approved execution finished")
        }));
    }

    #[test]
    fn rejecting_pending_api_input_returns_to_waiting_input() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let mut request = api_request(tempdir.path(), "", "https://example.invalid/v1".into());
        request.execution_policy = Some(manual_approval_policy());
        let session = service.create_session(request).expect("create session");

        service
            .submit_input(
                &session.session.id,
                AgentSessionInputRequest {
                    text: "reject this".into(),
                },
            )
            .expect("submit input");

        let envelope = service
            .resolve_approval(
                &session.session.id,
                AgentSessionApprovalRequest { approved: false },
            )
            .expect("reject input");

        assert_eq!(envelope.session.status, AgentSessionStatus::WaitingInput);
        assert!(envelope.session.pending_approval.is_none());
        assert!(envelope
            .events
            .iter()
            .any(|event| event.text.as_deref() == Some("Execution rejected.")));
    }

    #[test]
    fn test_provider_reports_api_connectivity() {
        let service = AgentService::new();
        let base_url = spawn_mock_http_server("/v1/models", r#"{"data":[{"id":"gpt-test"}]}"#);

        let result = service
            .test_provider(AgentProviderTestRequest {
                provider_id: "api-remote".into(),
                model: Some("gpt-test".into()),
                provider_config: Some(AgentSessionProviderConfig {
                    command: None,
                    base_url: Some(base_url),
                    auth_env: Some("OMNITERM_TEST_TOKEN".into()),
                    api_key: Some("test-key".into()),
                }),
            })
            .expect("provider test");

        assert!(result.ok);
        assert!(result.summary.contains("/models"));
    }

    #[test]
    fn cancelled_session_rejects_follow_up_input() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let session = service
            .create_session(api_request(
                tempdir.path(),
                "",
                "https://example.invalid/v1".into(),
            ))
            .expect("create session");

        let envelope = service
            .cancel_session(&session.session.id)
            .expect("cancel session");
        assert_eq!(envelope.session.status, AgentSessionStatus::Cancelled);

        let error = service
            .submit_input(
                &session.session.id,
                AgentSessionInputRequest {
                    text: "retry".into(),
                },
            )
            .expect_err("cancelled session should reject input");

        assert!(error.contains("is no longer accepting input"));
    }

    #[test]
    fn create_session_rejects_unknown_provider() {
        let service = AgentService::new();

        let error = service
            .create_session(CreateAgentSessionRequest {
                provider_id: "missing-provider".into(),
                prompt: "hi".into(),
                title: None,
                cwd: None,
                model: None,
                provider_config: None,
                execution_policy: None,
            })
            .expect_err("unknown provider should fail");

        assert!(error.contains("Unknown provider"));
    }

    #[test]
    fn create_session_rejects_provider_blocked_by_execution_policy() {
        let tempdir = tempdir().expect("tempdir");
        let service = AgentService::new();
        let mut request = api_request(tempdir.path(), "", "https://example.invalid/v1".into());
        request.execution_policy = Some(AgentExecutionPolicy {
            approval_policy: AgentApprovalPolicy::Auto,
            allow_local_cli: true,
            allow_remote_api: false,
        });

        let error = service
            .create_session(request)
            .expect_err("provider should be blocked");

        assert!(error.contains("blocks remote API"));
    }
}
