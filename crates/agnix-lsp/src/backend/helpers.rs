use super::*;
use std::path::{Component, Path, PathBuf};

pub(crate) fn create_error_diagnostic(code: &str, message: String) -> Diagnostic {
    Diagnostic {
        range: Range {
            start: Position {
                line: 0,
                character: 0,
            },
            end: Position {
                line: 0,
                character: 0,
            },
        },
        severity: Some(DiagnosticSeverity::ERROR),
        code: Some(NumberOrString::String(code.to_string())),
        code_description: None,
        source: Some("agnix".to_string()),
        message,
        related_information: None,
        tags: None,
        data: None,
    }
}

/// Normalize path components without filesystem access.
/// Resolves `.` and `..` logically - used when `canonicalize()` fails.
/// Expects absolute paths (LSP URIs always produce absolute paths).
pub(crate) fn normalize_path(path: &Path) -> PathBuf {
    let mut components: Vec<Component<'_>> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                match components.last() {
                    Some(Component::Normal(_)) => {
                        components.pop();
                    }
                    // Cannot traverse above root or prefix - silently drop
                    Some(Component::RootDir) | Some(Component::Prefix(_)) => {}
                    _ => components.push(component),
                }
            }
            _ => components.push(component),
        }
    }
    components.iter().collect()
}

/// The URI under which the project-level findings of the document `uri` are
/// kept.
///
/// Core names a file by its path below the canonical workspace root. A client
/// can spell the same file in another way: it escapes more characters, as VS
/// Code does with `(` and `@`, or it goes through a symbolic link. The file
/// name itself stays, since a linked file has findings of its own.
pub(crate) fn project_file(uri: &Url) -> Url {
    let Ok(path) = uri.to_file_path() else {
        return uri.clone();
    };
    let parent = path.parent().and_then(|parent| parent.canonicalize().ok());
    let resolved = match (parent, path.file_name()) {
        (Some(parent), Some(name)) => parent.join(name),
        _ => path,
    };
    Url::from_file_path(resolved).unwrap_or_else(|()| uri.clone())
}

impl Backend {
    /// The project-level findings of the document `uri` from the last run.
    pub(crate) async fn project_diagnostics(&self, uri: &Url) -> Vec<Diagnostic> {
        let file = project_file(uri);
        let findings = self.project_level_diagnostics.read().await;
        findings.get(&file).cloned().unwrap_or_default()
    }

    /// The URI under which the client sees `file` while it is not open: below
    /// the workspace root as the client named it.
    pub(crate) async fn unopened_uri(&self, file: &Url) -> Url {
        let root = self.workspace_root.read().await;
        let canonical_root = self.workspace_root_canonical.read().await;
        let (Some(root), Some(canonical_root)) = (&*root, &*canonical_root) else {
            return file.clone();
        };
        file.to_file_path()
            .ok()
            .and_then(|path| Some(root.join(path.strip_prefix(canonical_root).ok()?)))
            .and_then(|path| Url::from_file_path(path).ok())
            .unwrap_or_else(|| file.clone())
    }

    /// Open documents show the findings of `file` under the client's own URIs.
    /// Take them off the URI that showed them while it was not open.
    pub(crate) async fn clear_unopened_uri(&self, file: &Url, open_uris: &[Url]) {
        let unopened = self.unopened_uri(file).await;
        if open_uris.contains(&unopened) {
            return;
        }
        {
            let mut shown = self.project_diagnostics_uris.write().await;
            shown.remove(&unopened);
            shown.extend(open_uris.iter().cloned());
        }
        self.client
            .publish_diagnostics(unopened, vec![], None)
            .await;
    }

    /// The URIs of the open documents, by the file their findings are kept
    /// under.
    pub(crate) async fn open_files(&self) -> HashMap<Url, Vec<Url>> {
        let uris: Vec<Url> = self.documents.read().await.keys().cloned().collect();
        let mut files: HashMap<Url, Vec<Url>> = HashMap::new();
        for uri in uris {
            files.entry(project_file(&uri)).or_default().push(uri);
        }
        files
    }

    /// Whether `uri` is `.agnix.toml`, or a `base.agnix.toml` it can extend.
    pub(crate) fn is_config_file(uri: &Url) -> bool {
        uri.path().to_ascii_lowercase().ends_with(".agnix.toml")
    }

    /// Check if a file path is relevant to project-level rules.
    ///
    /// Returns true for instruction files (CLAUDE.md, AGENTS.md, .clinerules,
    /// .cursorrules, copilot-instructions.md, etc.) and .agnix.toml config.
    pub(crate) fn is_project_level_trigger(path: &Path) -> bool {
        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(name) => name,
            None => return false,
        };

        // .agnix.toml config changes affect all rules
        if file_name.eq_ignore_ascii_case(".agnix.toml") {
            return true;
        }

        // Instruction files that affect project-level cross-file checks
        file_name.eq_ignore_ascii_case("claude.md")
            || file_name.eq_ignore_ascii_case("claude.local.md")
            || file_name.eq_ignore_ascii_case("agents.md")
            || file_name.eq_ignore_ascii_case("agents.local.md")
            || file_name.eq_ignore_ascii_case("agents.override.md")
            || file_name.eq_ignore_ascii_case("gemini.md")
            || file_name.eq_ignore_ascii_case("gemini.local.md")
            || file_name.eq_ignore_ascii_case(".clinerules")
            || file_name.eq_ignore_ascii_case(".cursorrules")
            || file_name.eq_ignore_ascii_case(".cursorrules.md")
            || file_name.eq_ignore_ascii_case("copilot-instructions.md")
            || file_name.to_lowercase().ends_with(".instructions.md")
            || file_name.to_lowercase().ends_with(".mdc")
            || matches!(
                agnix_core::detect_file_type(path),
                agnix_core::FileType::CursorRule
            )
            || file_name.eq_ignore_ascii_case("opencode.json")
            || file_name.eq_ignore_ascii_case("opencode.jsonc")
    }

    /// Get cached document content for a URI.
    pub(crate) async fn get_document_content(&self, uri: &Url) -> Option<Arc<String>> {
        self.documents.read().await.get(uri).cloned()
    }

    /// Get a document's content and the version it has. Both locks are held, in
    /// the order the events take them, so the two belong together.
    pub(crate) async fn get_document(&self, uri: &Url) -> Option<(Arc<String>, Option<i32>)> {
        let documents = self.documents.read().await;
        let versions = self.document_versions.read().await;
        let content = documents.get(uri)?.clone();
        Some((content, versions.get(uri).copied()))
    }

    /// Get the latest document version reported by the client for a URI.
    ///
    /// Returns `None` if the document has not been opened or has been closed.
    pub(crate) async fn get_document_version(&self, uri: &Url) -> Option<i32> {
        self.document_versions.read().await.get(uri).copied()
    }
}
