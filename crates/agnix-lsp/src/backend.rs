//! LSP backend implementation for agnix.
//!
//! Implements the Language Server Protocol using tower-lsp, providing
//! real-time validation of agent configuration files.

use std::collections::{HashMap, HashSet};
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use arc_swap::ArcSwap;
use tokio::sync::{Mutex, RwLock};
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer};

use crate::code_actions::fixes_to_code_actions_with_diagnostic;
use crate::completion_provider::completion_items_for_document;
use crate::diagnostic_mapper::{
    deserialize_fixes, fits_text, set_text_id, text_id, to_lsp_diagnostic, to_lsp_diagnostics,
};
use crate::hover_provider::hover_at_position;

pub(crate) mod events;
pub(crate) mod fix_all;
pub(crate) mod helpers;
pub(crate) mod revalidation;

use fix_all::{FIX_ALL_ON_SAVE, FIX_ALL_SAFE, FIX_ALL_UNSAFE, asks_for, pin_to_version};
use helpers::{create_error_diagnostic, normalize_path};
use revalidation::{ConfigSources, read_config_file};
#[cfg(test)]
use revalidation::{
    MAX_CONFIG_REVALIDATION_CONCURRENCY, config_revalidation_concurrency, for_each_bounded,
};
/// LSP backend that handles validation requests.
///
/// The backend maintains a connection to the LSP client and validates
/// files on open, change, and save events. It also provides code actions
/// for quick fixes and hover documentation for configuration fields.
///
/// # Performance Notes
///
/// Both `LintConfig` and `ValidatorRegistry` are cached and reused across
/// validations to avoid repeated allocations.
#[derive(Clone)]
pub struct Backend {
    pub(crate) client: Client,
    /// Cached lint configuration reused across validations.
    /// Wrapped in ArcSwap for lock-free reads. Merged from `config_sources` and
    /// swapped whenever one of them changes.
    pub(crate) config: Arc<ArcSwap<agnix_core::LintConfig>>,
    /// What `config` is merged from.
    pub(crate) config_sources: Arc<Mutex<ConfigSources>>,
    /// Whether the client can watch files for the server. Set by initialize().
    pub(crate) client_watches_files: Arc<AtomicBool>,
    /// Whether the client supports edits that name the version they are for. It
    /// has to do so to refuse them once the user has typed. Set by initialize().
    pub(crate) client_checks_versions: Arc<AtomicBool>,
    /// Workspace root path for boundary validation (security).
    /// Set during initialize() from the client's root_uri.
    pub(crate) workspace_root: Arc<RwLock<Option<PathBuf>>>,
    /// Canonicalized workspace root cached at initialize() to avoid blocking I/O on hot paths.
    pub(crate) workspace_root_canonical: Arc<RwLock<Option<PathBuf>>>,
    pub(crate) documents: Arc<RwLock<HashMap<Url, Arc<String>>>>,
    /// Tracks the latest document version from the client (did_open / did_change).
    /// Used to tag published diagnostics with the version they were computed against.
    pub(crate) document_versions: Arc<RwLock<HashMap<Url, i32>>>,
    /// Monotonic generation incremented on each config change.
    /// Used to drop stale diagnostics from older revalidation batches.
    pub(crate) config_generation: Arc<AtomicU64>,
    /// Monotonic generation incremented on each project validation.
    /// Used to drop stale project-level diagnostics from slower validation runs.
    pub(crate) project_validation_generation: Arc<AtomicU64>,
    /// Cached validator registry reused across validations.
    /// Immutable after construction; Arc enables sharing across spawn_blocking tasks.
    pub(crate) registry: Arc<agnix_core::ValidatorRegistry>,
    /// Cached project-level diagnostics per file (from validate_project_rules),
    /// under the URI that `helpers::project_file` gives.
    /// Stored separately so they can be merged with per-file diagnostics at publish time.
    pub(crate) project_level_diagnostics: Arc<RwLock<HashMap<Url, Vec<Diagnostic>>>>,
    /// Tracks which client URIs received project-level diagnostics so stale ones can be cleared.
    pub(crate) project_diagnostics_uris: Arc<RwLock<HashSet<Url>>>,
}

impl Backend {
    /// Create a new backend instance with the given client connection.
    pub fn new(client: Client) -> Self {
        Self {
            client,
            config: Arc::new(ArcSwap::from_pointee(agnix_core::LintConfig::default())),
            config_sources: Arc::new(Mutex::new(ConfigSources::default())),
            client_watches_files: Arc::new(AtomicBool::new(false)),
            client_checks_versions: Arc::new(AtomicBool::new(false)),
            workspace_root: Arc::new(RwLock::new(None)),
            workspace_root_canonical: Arc::new(RwLock::new(None)),
            documents: Arc::new(RwLock::new(HashMap::new())),
            document_versions: Arc::new(RwLock::new(HashMap::new())),
            config_generation: Arc::new(AtomicU64::new(0)),
            project_validation_generation: Arc::new(AtomicU64::new(0)),
            registry: Arc::new(agnix_core::ValidatorRegistry::with_defaults()),
            project_level_diagnostics: Arc::new(RwLock::new(HashMap::new())),
            project_diagnostics_uris: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    /// Spawn project-level validation in a background task.
    ///
    /// Logs a warning if the spawned task panics, preventing silent failures.
    pub(crate) fn spawn_project_validation(&self) {
        let backend = self.clone();
        let client = self.client.clone();
        tokio::spawn(async move {
            let result = tokio::spawn(async move {
                backend.validate_project_rules_and_publish().await;
            })
            .await;
            if let Err(e) = result {
                client
                    .log_message(
                        MessageType::ERROR,
                        format!("Project-level validation task panicked: {}", e),
                    )
                    .await;
            }
        });
    }

    /// Ask the client to report changes of `.agnix.toml`, which editors do not
    /// open in this server.
    ///
    /// The request runs in its own task: a handler that waits for the client
    /// would hold one of the few handler slots.
    fn spawn_config_file_watch(&self) {
        // A configuration can `extend` another one, which has its own name.
        let watchers = ["**/.agnix.toml", "**/*.agnix.toml"].map(|pattern| FileSystemWatcher {
            glob_pattern: GlobPattern::String(pattern.to_string()),
            kind: None,
        });
        let registration = Registration {
            id: "agnix-config-file".to_string(),
            method: "workspace/didChangeWatchedFiles".to_string(),
            register_options: Some(serde_json::json!({ "watchers": watchers })),
        };
        let client = self.client.clone();
        tokio::spawn(async move {
            if let Err(e) = client.register_capability(vec![registration]).await {
                client
                    .log_message(
                        MessageType::WARNING,
                        format!("The editor does not report changes of .agnix.toml: {e}"),
                    )
                    .await;
            }
        });
    }

    /// Run validation on a file in a blocking task.
    ///
    /// agnix-core validation is CPU-bound and synchronous, so we run it
    /// in a blocking task to avoid blocking the async runtime.
    ///
    /// Both `LintConfig` and `ValidatorRegistry` are cloned from cached
    /// instances to avoid repeated allocations on each validation.
    pub(crate) async fn validate_file(&self, path: PathBuf) -> Vec<Diagnostic> {
        let config = self.config.load_full();
        let registry = Arc::clone(&self.registry);
        let document = path.clone();
        let result = tokio::task::spawn_blocking(move || {
            let outcome = agnix_core::validate_file_with_registry(&path, &config, &registry)?;
            // The columns need the text of the lines they are in.
            let text = if outcome.diagnostics().is_empty() {
                String::new()
            } else {
                // An editor drops a byte order mark when it opens the file.
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                text.trim_start_matches('\u{FEFF}').to_string()
            };
            Ok::<_, agnix_core::LintError>((outcome, text))
        })
        .await;

        match result {
            Ok(Ok((outcome, text))) => document_diagnostics(
                &document,
                &text,
                self.editor_diagnostics(&document, outcome.into_diagnostics()),
            ),
            Ok(Err(e)) => vec![create_error_diagnostic(
                "agnix::validation-error",
                format!("Validation error: {}", e),
            )],
            Err(e) => vec![create_error_diagnostic(
                "agnix::internal-error",
                format!("Internal error: {}", e),
            )],
        }
    }

    /// The diagnostics the editor shows for `path`.
    ///
    /// A `REVIEW.md` typed as review instructions was generic Markdown before
    /// it had a type, and the editor skips generic Markdown to avoid false
    /// positives on developer docs. It still runs the three generic Markdown
    /// validators in the CLI, so here only the findings of its own validator
    /// are kept: opening the file shows the REVIEW.md rules and nothing the
    /// editor suppressed before.
    fn editor_diagnostics(
        &self,
        path: &std::path::Path,
        diagnostics: Vec<agnix_core::Diagnostic>,
    ) -> Vec<agnix_core::Diagnostic> {
        use agnix_core::FileType;
        // Only a REVIEW.md can have this type; other files skip the lookup.
        if path.file_name().and_then(|name| name.to_str()) != Some("REVIEW.md") {
            return diagnostics;
        }
        let config = self.config.load();
        if agnix_core::resolve_file_type(path, &config) != FileType::ReviewMd {
            return diagnostics;
        }
        let own_rules: Vec<&str> = self
            .registry
            .validators_for(FileType::ReviewMd)
            .iter()
            .filter(|validator| validator.name() == "ReviewMdValidator")
            .flat_map(|validator| validator.metadata().rule_ids.iter().copied())
            .collect();
        diagnostics
            .into_iter()
            // A read failure (`file::...`) is about the file, not a Markdown
            // finding, and stays.
            .filter(|diagnostic| {
                own_rules.contains(&diagnostic.rule.as_str())
                    || diagnostic.rule.starts_with("file::")
            })
            .collect()
    }

    /// Validate from cached content and publish diagnostics.
    ///
    /// Used for did_change events where we have the content in memory.
    /// This avoids reading from disk and provides real-time feedback.
    pub(crate) async fn validate_from_content_and_publish(
        &self,
        uri: Url,
        expected_config_generation: Option<u64>,
    ) {
        let file_path = match uri.to_file_path() {
            Ok(p) => p,
            Err(()) => {
                self.client
                    .log_message(MessageType::WARNING, format!("Invalid file URI: {}", uri))
                    .await;
                return;
            }
        };

        // Security: Validate file is within workspace boundaries
        if self.is_outside_workspace(&file_path).await {
            self.client
                .log_message(
                    MessageType::WARNING,
                    format!("File outside workspace boundary: {}", uri),
                )
                .await;
            return;
        }

        // Skip generic markdown files in LSP to avoid false positives on
        // developer docs, project specs, etc. Only validate files that are
        // specifically identified as agent configuration files.
        {
            let config = self.config.load();
            let file_type = agnix_core::resolve_file_type(&file_path, &config);
            if file_type.is_generic() {
                // Clear any stale results of the file itself
                let diagnostics = self.project_diagnostics(&uri).await;
                // Read version just-in-time to minimize TOCTOU window
                let version = self.get_document_version(&uri).await;
                self.client
                    .publish_diagnostics(uri, diagnostics, version)
                    .await;
                return;
            }
        }

        // Get content from cache and capture version at same time to avoid TOCTOU
        // between content validation and version publish
        let (content, expected_content, captured_version) = {
            let docs = self.documents.read().await;
            match docs.get(&uri) {
                Some(cached) => {
                    let snapshot = Arc::clone(cached);
                    let version = self.get_document_version(&uri).await;
                    (Arc::clone(&snapshot), Some(snapshot), version)
                }
                None => {
                    // Fall back to file-based validation
                    drop(docs);
                    let mut diagnostics = self.validate_file(file_path).await;
                    diagnostics.extend(self.project_diagnostics(&uri).await);
                    if !self
                        .should_publish_diagnostics(&uri, expected_config_generation, None)
                        .await
                    {
                        return;
                    }
                    // Read version just-in-time to minimize TOCTOU window
                    let version = self.get_document_version(&uri).await;
                    self.client
                        .publish_diagnostics(uri, diagnostics, version)
                        .await;
                    return;
                }
            }
        };

        let mut diagnostics = self.validate_content_diagnostics(file_path, content).await;

        // Merge cached project-level diagnostics for this URI (AGM-006, XP-004/005/006, VER-001)
        diagnostics.extend(self.project_diagnostics(&uri).await);

        if !self
            .should_publish_diagnostics(&uri, expected_config_generation, expected_content.as_ref())
            .await
        {
            return;
        }

        // Use version captured at time of content snapshot to avoid publishing
        // newer version with older (already-validated) diagnostics
        let version = captured_version;
        self.client
            .publish_diagnostics(uri, diagnostics, version)
            .await;
    }
}

impl Backend {
    /// Whether `path` is outside the workspace root, if there is one.
    pub(crate) async fn is_outside_workspace(&self, path: &std::path::Path) -> bool {
        let Some(ref workspace_root) = *self.workspace_root.read().await else {
            return false;
        };
        let (canonical_path, canonical_root) = match path.canonicalize() {
            Ok(path) => {
                let root = self
                    .workspace_root_canonical
                    .read()
                    .await
                    .clone()
                    .unwrap_or_else(|| normalize_path(workspace_root));
                (path, root)
            }
            Err(_) => (normalize_path(path), normalize_path(workspace_root)),
        };
        !canonical_path.starts_with(&canonical_root)
    }

    /// Validate a document's in-memory content and convert the diagnostics
    /// that belong to it (see [`own_diagnostics`]).
    pub(crate) async fn validate_content_diagnostics(
        &self,
        file_path: PathBuf,
        content: Arc<String>,
    ) -> Vec<Diagnostic> {
        match self
            .document_findings(file_path, Arc::clone(&content))
            .await
        {
            Ok(findings) => {
                let mut diagnostics = to_lsp_diagnostics(findings, &content);
                set_text_id(&mut diagnostics, &content);
                diagnostics
            }
            Err(e) => vec![create_error_diagnostic(
                "agnix::internal-error",
                format!("Internal error: {}", e),
            )],
        }
    }

    /// Validate a document's in-memory content. Returns the findings the
    /// editor shows for it.
    pub(crate) async fn document_findings(
        &self,
        file_path: PathBuf,
        content: Arc<String>,
    ) -> std::result::Result<Vec<agnix_core::Diagnostic>, tokio::task::JoinError> {
        let config = self.config.load_full();
        let registry = Arc::clone(&self.registry);
        let document = file_path.clone();
        let findings = tokio::task::spawn_blocking(move || {
            agnix_core::validate_content(&file_path, content.as_str(), &config, &registry)
        })
        .await?;
        Ok(own_diagnostics(
            &document,
            self.editor_diagnostics(&document, findings),
        ))
    }
}

/// The diagnostics to publish for the document at `document`, which holds
/// `text`: its [`own_diagnostics`], converted.
pub(crate) fn document_diagnostics(
    document: &std::path::Path,
    text: &str,
    diagnostics: Vec<agnix_core::Diagnostic>,
) -> Vec<Diagnostic> {
    to_lsp_diagnostics(own_diagnostics(document, diagnostics), text)
}

/// The diagnostics that belong to the document at `document`.
///
/// A validator can report on a file other than the one it validates: AMP-003
/// reports invalid `globs` in the file an AGENTS.md @-mentions, and XP-SK-003
/// reports credentials in a skill's bundled files. Their line and column
/// belong to that other file, so publishing them on the open document would
/// show them at a wrong position (and offer their fixes there). They are
/// dropped: the CLI and project runs report them on their own file, and the
/// LSP cannot publish them for the other file's URI without overwriting that
/// file's own diagnostics.
fn own_diagnostics(
    document: &std::path::Path,
    diagnostics: Vec<agnix_core::Diagnostic>,
) -> Vec<agnix_core::Diagnostic> {
    diagnostics
        .into_iter()
        .filter(|diagnostic| same_file(&diagnostic.file, document))
        .collect()
}

/// Whether two paths name the same file: equal, equal after resolving `.`
/// and `..`, or equal after canonicalization (symlinked directories).
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    if a == b || normalize_path(a) == normalize_path(b) {
        return true;
    }
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

#[cfg(test)]
impl Backend {
    /// Creates a Backend with a disconnected client suitable for unit tests.
    /// The client has no transport - diagnostics published to it are silently dropped.
    pub(crate) fn new_test() -> Self {
        let (service, _socket) = tower_lsp::LspService::new(Backend::new);
        service.inner().clone()
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        let workspace = params.capabilities.workspace.unwrap_or_default();
        let watches_files = workspace
            .did_change_watched_files
            .and_then(|watched| watched.dynamic_registration)
            .unwrap_or(false);
        self.client_watches_files
            .store(watches_files, Ordering::SeqCst);
        let checks_versions = workspace
            .workspace_edit
            .and_then(|edit| edit.document_changes)
            .unwrap_or(false);
        self.client_checks_versions
            .store(checks_versions, Ordering::SeqCst);
        let mut code_action_kinds = vec![CodeActionKind::QUICKFIX];
        if checks_versions {
            code_action_kinds.extend([FIX_ALL_ON_SAVE, FIX_ALL_SAFE, FIX_ALL_UNSAFE]);
        }

        // Capture workspace root for path boundary validation
        if let Some(root_uri) = params.root_uri {
            if let Ok(root_path) = root_uri.to_file_path() {
                *self.workspace_root.write().await = Some(root_path.clone());
                *self.workspace_root_canonical.write().await = Some(
                    root_path
                        .canonicalize()
                        .unwrap_or_else(|_| normalize_path(&root_path)),
                );

                // Applied even without a file: the default configuration needs
                // the workspace root for steering references and other
                // workspace-relative validation.
                let file_config = match read_config_file(&root_path) {
                    Ok(config) => config,
                    Err(e) => {
                        tracing::warn!(error = %e, root = %root_path.display(), "failed to load workspace .agnix.toml");
                        // Log error but continue with default config
                        self.client
                            .log_message(
                                MessageType::WARNING,
                                format!("Failed to load .agnix.toml: {}", e),
                            )
                            .await;
                        agnix_core::LintConfig::default()
                    }
                };
                let mut sources = self.config_sources.lock().await;
                sources.file = file_config;
                self.merge_config(&sources).await;
            }
        }

        // Start project-level validation early so diagnostics are available
        // as soon as files are opened. Runs asynchronously in the background.
        self.spawn_project_validation();

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                code_action_provider: Some(CodeActionProviderCapability::Options(
                    CodeActionOptions {
                        code_action_kinds: Some(code_action_kinds),
                        ..Default::default()
                    },
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions {
                    resolve_provider: Some(false),
                    trigger_characters: Some(vec![":".to_string(), "\"".to_string()]),
                    ..Default::default()
                }),
                execute_command_provider: Some(ExecuteCommandOptions {
                    commands: vec!["agnix.validateProjectRules".to_string()],
                    ..Default::default()
                }),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "agnix-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "agnix-lsp initialized")
            .await;
        if self.client_watches_files.load(Ordering::SeqCst) {
            self.spawn_config_file_watch();
        }
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.handle_did_open(params).await;
    }
    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        self.handle_did_change(params).await;
    }
    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        self.handle_did_save(params).await;
    }
    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        self.handle_did_close(params).await;
    }
    async fn did_change_watched_files(&self, params: DidChangeWatchedFilesParams) {
        if params.changes.iter().any(|c| Self::is_config_file(&c.uri)) {
            self.reload_config_file().await;
        }
        // A file that comes or goes changes what the project rules compare.
        // Saves arrive as `didSave`.
        let project_file_moved = params.changes.iter().any(|change| {
            change.typ != FileChangeType::CHANGED
                && !Self::is_config_file(&change.uri)
                && change
                    .uri
                    .to_file_path()
                    .is_ok_and(|path| Self::is_project_level_trigger(&path))
        });
        if project_file_moved {
            self.spawn_project_validation();
        }
    }

    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        let uri = &params.text_document.uri;

        let Some((content, version)) = self.get_document(uri).await else {
            return Ok(None);
        };
        // Neovim before 0.13 can open a document as version 0, and applies an
        // edit for version 0 to any later text.
        let version = version
            .filter(|version| *version > 0 && self.client_checks_versions.load(Ordering::SeqCst));

        // Source actions are for a request that names their kind. An answer
        // can arrive after the user typed on, so a client that does not check
        // the version gets none: the edit would delete parts of the new text.
        let only = params.context.only.as_deref();
        let only = only.filter(|only| !only.is_empty());
        let mut actions = match only {
            Some(only) if version.is_some() => self.fix_all_actions(uri, &content, only).await,
            _ => Vec::new(),
        };
        let diagnostics = match only {
            Some(only) if !asks_for(only, &CodeActionKind::QUICKFIX) => &[],
            _ => params.context.diagnostics.as_slice(),
        };
        let text_id = text_id(&content);

        // Extract fixes from diagnostics that overlap with the request range
        for diag in diagnostics {
            // Check if this diagnostic overlaps with the requested range
            let diag_range = &diag.range;
            let req_range = &params.range;

            let overlaps = diag_range.start.line <= req_range.end.line
                && diag_range.end.line >= req_range.start.line;

            if !overlaps {
                continue;
            }

            // The client holds diagnostics of an older text while a change is
            // being validated. Their fixes would edit the wrong place.
            if !fits_text(diag.data.as_ref(), &text_id) {
                continue;
            }

            // Deserialize fixes from diagnostic.data
            let fixes = deserialize_fixes(diag.data.as_ref());
            if !fixes.is_empty() {
                actions.extend(fixes_to_code_actions_with_diagnostic(
                    uri,
                    &fixes,
                    content.as_str(),
                    diag,
                ));
            }
        }

        if let Some(version) = version {
            for action in &mut actions {
                pin_to_version(action, version);
            }
        }

        if actions.is_empty() {
            Ok(None)
        } else {
            Ok(Some(
                actions
                    .into_iter()
                    .map(CodeActionOrCommand::CodeAction)
                    .collect(),
            ))
        }
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = &params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        // Get document content
        let content = match self.get_document_content(uri).await {
            Some(c) => c,
            None => return Ok(None),
        };

        let config = self.config.load();
        let file_type = uri
            .to_file_path()
            .ok()
            .map(|path| agnix_core::resolve_file_type(&path, &config))
            .unwrap_or(agnix_core::FileType::Unknown);
        if matches!(file_type, agnix_core::FileType::Unknown) || file_type.is_generic() {
            return Ok(None);
        }

        // Get hover info for the position
        Ok(hover_at_position(file_type, content.as_str(), position))
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let uri = &params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;
        let path = match uri.to_file_path() {
            Ok(path) => path,
            Err(_) => return Ok(None),
        };

        let content = match self.get_document_content(uri).await {
            Some(c) => c,
            None => return Ok(None),
        };

        let config = self.config.load();
        let items = completion_items_for_document(&path, content.as_str(), position, &config);
        if items.is_empty() {
            Ok(None)
        } else {
            Ok(Some(CompletionResponse::Array(items)))
        }
    }

    async fn did_change_configuration(&self, params: DidChangeConfigurationParams) {
        self.handle_did_change_configuration(params).await;
    }
    async fn execute_command(
        &self,
        params: ExecuteCommandParams,
    ) -> Result<Option<serde_json::Value>> {
        match params.command.as_str() {
            "agnix.validateProjectRules" => {
                self.client
                    .log_message(
                        MessageType::INFO,
                        "Running project-level validation (via executeCommand)",
                    )
                    .await;
                self.validate_project_rules_and_publish().await;
                Ok(None)
            }
            _ => {
                self.client
                    .log_message(
                        MessageType::WARNING,
                        format!("Unknown command: {}", params.command),
                    )
                    .await;
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests;
