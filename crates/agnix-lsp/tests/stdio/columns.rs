//! Where a finding is drawn on its line. LSP columns count UTF-16 code units
//! from 0.

use crate::client::{Editor, file_uri, workspace};

/// Open `name` with `text` in a project that has a `setup.md`, and return the
/// start line and column of `rule`.
fn start_of(name: &str, text: &str, rule: &str) -> (u64, u64) {
    let (_dir, root) = workspace();
    std::fs::write(root.join("setup.md"), "# Setup\n").unwrap();
    let uri = file_uri(&root.join(name));
    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, text);
    assert!(
        editor.wait_until(&uri, |shown| shown.has(rule)),
        "{rule} is not in {:?}",
        editor.shown(&uri).rules()
    );
    let shown = editor.shown(&uri);
    let start = &shown.find(rule).unwrap()["range"]["start"];
    (
        start["line"].as_u64().unwrap(),
        start["character"].as_u64().unwrap(),
    )
}

/// The position of `needle` in `text`, as LSP counts it.
fn position_of(text: &str, needle: &str) -> (u64, u64) {
    let before = &text[..text.find(needle).unwrap()];
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    (
        before.matches('\n').count() as u64,
        before[line_start..].encode_utf16().count() as u64,
    )
}

/// Check the start of `rule` when its line is `before` followed by `marked`.
fn assert_starts_at(before: &str, marked: &str, rule: &str) {
    let text = format!("# Project\n\n{before}{marked} now\n");
    assert_eq!(
        start_of("CLAUDE.md", &text, rule),
        position_of(&text, marked),
        "{rule} after {before:?}"
    );
}

/// Core counted the columns of this rule in bytes.
#[test]
fn a_missing_import_after_non_ascii_text_starts_at_its_own_column() {
    for before in ["See ", "ראה ", "😀 "] {
        assert_starts_at(before, "@missing.md", "CC-MEM-001");
    }
}

/// Core counts columns in characters. An emoji is one character and two UTF-16
/// units, so its column has to be converted.
#[test]
fn a_quoted_import_after_an_emoji_starts_at_its_own_column() {
    for before in ["See ", "ראה ", "😀 "] {
        assert_starts_at(before, "@\"setup.md\"", "CC-MEM-019");
    }
}

/// The MCP rules reported a column from 0 where the other rules report it from
/// 1, so these findings started one column early even in plain ASCII.
#[test]
fn an_mcp_finding_starts_at_its_key() {
    let text = "{\n  \"jsonrpc\": \"1.0\",\n  \"mcpServers\": {}\n}\n";
    assert_eq!(
        start_of(".mcp.json", text, "MCP-001"),
        position_of(text, "\"jsonrpc\"")
    );
}
