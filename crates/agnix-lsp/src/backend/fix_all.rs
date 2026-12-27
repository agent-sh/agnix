//! Code actions that fix a whole document with one edit.

use super::*;
use crate::code_actions::fixes_to_text_edits;
use agnix_core::{FixApplyMode, select_fixes_for_content, select_text_keeping_fixes};
use rust_i18n::t;

/// The safe fixes that keep everything the user wrote. Editors run
/// `source.fixAll` and the kinds below it on save, where nobody looks at the
/// result, so no fix that deletes something belongs here.
pub(crate) const FIX_ALL_ON_SAVE: CodeActionKind = CodeActionKind::new("source.fixAll.agnix");

/// The fixes of `agnix --fix-safe`, deletions included. Like the next kind it
/// is not below `source.fixAll`, so it runs only when it is asked for by name.
pub(crate) const FIX_ALL_SAFE: CodeActionKind = CodeActionKind::new("source.agnix.fixAllSafe");

/// The fixes of `agnix --fix-unsafe`: all of them, also those to review.
pub(crate) const FIX_ALL_UNSAFE: CodeActionKind = CodeActionKind::new("source.agnix.fixAllUnsafe");

/// Whether a request limited to `only` asks for `kind`. A kind includes the
/// kinds below it: `source.fixAll` includes `source.fixAll.agnix`. The kinds
/// that may delete are not part of a plain `source`, which an editor can also
/// be told to run on save.
pub(crate) fn asks_for(only: &[CodeActionKind], kind: &CodeActionKind) -> bool {
    let by_name = [FIX_ALL_SAFE, FIX_ALL_UNSAFE].contains(kind);
    only.iter().any(|asked| {
        let asked = asked.as_str();
        if by_name && !asked.starts_with("source.agnix") {
            return false;
        }
        kind.as_str()
            .strip_prefix(asked)
            .is_some_and(|rest| asked.is_empty() || rest.is_empty() || rest.starts_with('.'))
    })
}

/// Tie the edit of `action` to `version` of its document. The client then
/// refuses it when the user has typed since.
pub(crate) fn pin_to_version(action: &mut CodeAction, version: i32) {
    let Some(edit) = &mut action.edit else {
        return;
    };
    let edits = edit.changes.take().unwrap_or_default();
    edit.document_changes = Some(DocumentChanges::Edits(
        edits
            .into_iter()
            .map(|(uri, edits)| TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier {
                    uri,
                    version: Some(version),
                },
                edits: edits.into_iter().map(OneOf::Left).collect(),
            })
            .collect(),
    ));
}

impl Backend {
    /// The fix-all actions among `only` for the open document `uri` with this
    /// text. The text is validated here, so the edit never depends on the
    /// diagnostics the client holds.
    pub(crate) async fn fix_all_actions(
        &self,
        uri: &Url,
        content: &Arc<String>,
        only: &[CodeActionKind],
    ) -> Vec<CodeAction> {
        let kinds = [
            (FIX_ALL_ON_SAVE, t!("lsp.fix_all.on_save")),
            (FIX_ALL_SAFE, t!("lsp.fix_all.safe")),
            (FIX_ALL_UNSAFE, t!("lsp.fix_all.unsafe")),
        ];
        if !kinds.iter().any(|(kind, _)| asks_for(only, kind)) {
            return Vec::new();
        }
        let Ok(path) = uri.to_file_path() else {
            return Vec::new();
        };
        if self.is_outside_workspace(&path).await
            || agnix_core::resolve_file_type(&path, &self.config.load()).is_generic()
        {
            return Vec::new();
        }
        let Ok(findings) = self.document_findings(path, Arc::clone(content)).await else {
            return Vec::new();
        };

        kinds
            .into_iter()
            .filter(|(kind, _)| asks_for(only, kind))
            .filter_map(|(kind, title)| {
                let fixes = if kind == FIX_ALL_UNSAFE {
                    select_fixes_for_content(content, &findings, FixApplyMode::All)
                } else if kind == FIX_ALL_SAFE {
                    select_fixes_for_content(content, &findings, FixApplyMode::SafeOnly)
                } else {
                    select_text_keeping_fixes(content, &findings)
                };
                if fixes.is_empty() {
                    return None;
                }
                let safe = fixes.iter().filter(|fix| fix.is_safe()).count();
                // What the edit holds, so a client can tell the user.
                let data = serde_json::json!({"safe": safe, "review": fixes.len() - safe});
                let edits = fixes_to_text_edits(&fixes, content);
                Some(CodeAction {
                    title: title.to_string(),
                    kind: Some(kind),
                    edit: Some(WorkspaceEdit {
                        changes: Some(HashMap::from([(uri.clone(), edits)])),
                        ..Default::default()
                    }),
                    data: Some(data),
                    ..Default::default()
                })
            })
            .collect()
    }
}
