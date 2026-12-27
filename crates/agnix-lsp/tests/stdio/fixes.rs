//! Quick fixes, and fixes for a whole document.

use crate::client::{Editor, file_uri, workspace};
use serde_json::{Value, json};
use std::path::Path;

/// Apply one text edit the way an editor does: columns are UTF-16 code units.
fn apply(text: &str, edit: &Value) -> String {
    let offset = |position: &Value| {
        let line = position["line"].as_u64().unwrap() as usize;
        let mut units = position["character"].as_u64().unwrap() as usize;
        let start: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
        let mut end = start;
        for ch in text[start..].chars() {
            if units == 0 || ch == '\n' {
                break;
            }
            units -= ch.len_utf16();
            end += ch.len_utf8();
        }
        end
    };
    let (start, end) = (
        offset(&edit["range"]["start"]),
        offset(&edit["range"]["end"]),
    );
    let new_text = edit["newText"].as_str().unwrap();
    format!("{}{new_text}{}", &text[..start], &text[end..])
}

/// An editor that applies an edit only to the version it was made for.
fn start(root: &Path) -> Editor {
    Editor::start_with(
        &file_uri(root),
        json!({"workspace": {"workspaceEdit": {"documentChanges": true}}}),
    )
}

/// Apply all edits of an action for `version` of the document at once. Their
/// ranges refer to `text`, so the last one goes first.
fn apply_all(text: &str, uri: &str, version: i32, action: &Value) -> String {
    let edit = &action["edit"];
    assert!(edit["changes"].is_null(), "an edit without version: {edit}");
    assert_eq!(edit["documentChanges"].as_array().unwrap().len(), 1);
    let change = &edit["documentChanges"][0];
    assert_eq!(
        change["textDocument"],
        json!({"uri": uri, "version": version})
    );
    let edits = change["edits"].as_array().unwrap();
    edits
        .iter()
        .rev()
        .fold(text.to_string(), |text, edit| apply(&text, edit))
}

/// The text after each fix the server offers on `line` for `diagnostics`,
/// each applied on its own to `text`.
fn fixed_texts(
    editor: &mut Editor,
    uri: &str,
    line: u32,
    diagnostics: &[Value],
    text: &str,
) -> Vec<String> {
    let actions = editor.request(
        "textDocument/codeAction",
        json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": line, "character": 0}, "end": {"line": line, "character": 0}},
            "context": {"diagnostics": diagnostics}
        }),
    );
    let actions = actions.as_array().cloned().unwrap_or_default();
    actions
        .iter()
        .map(|action| {
            let edit = &action["edit"];
            let edits = if edit["documentChanges"].is_array() {
                &edit["documentChanges"][0]["edits"]
            } else {
                &edit["changes"][uri]
            };
            let edits = edits.as_array().unwrap();
            assert_eq!(edits.len(), 1, "{action}");
            apply(text, &edits[0])
        })
        .collect()
}

/// An editor sends the diagnostics it holds. While a change is being
/// validated they belong to the text before that change, so their byte
/// offsets no longer fit.
#[test]
fn a_fix_asked_for_with_older_diagnostics_does_not_edit_other_text() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join(".cursor/rules/ts.mdc"));
    let rule = |description: &str, foo: &str| {
        format!(
            "---\ndescription: {description}\n{foo}globs: \"**/*.ts\"\nalwaysApply: false\n---\n# Rules\nUse strict mode.\n"
        )
    };
    let before = rule("TS rules", "foo: 1\n");
    let after = rule("TS rules for the web client", "foo: 1\n");
    let wanted = rule("TS rules for the web client", "");

    let mut editor = Editor::start(&file_uri(&root));
    editor.open(&uri, &before);
    assert!(editor.wait_until(&uri, |shown| shown.has("CUR-005")));
    let older = editor.shown(&uri).diagnostics;
    editor.change(&uri, 2, &after);
    assert!(editor.wait_until(&uri, |shown| shown.version == Some(2)));

    // The current diagnostics give the right edit.
    let current = editor.shown(&uri).diagnostics;
    assert_eq!(
        fixed_texts(&mut editor, &uri, 2, &current, &after),
        std::slice::from_ref(&wanted)
    );
    for fixed in fixed_texts(&mut editor, &uri, 2, &older, &after) {
        assert_eq!(fixed, wanted, "the fix for `foo` edited other text");
    }
}

/// What the server offers for these kinds, without any diagnostics: they are
/// not needed to fix a whole document.
fn source_actions(editor: &mut Editor, uri: &str, only: &[&str]) -> Vec<Value> {
    let actions = editor.request(
        "textDocument/codeAction",
        json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}},
            "context": {"diagnostics": [], "only": only}
        }),
    );
    actions.as_array().cloned().unwrap_or_default()
}

const ON_SAVE: &str = "source.fixAll.agnix";
const SAFE: &str = "source.agnix.fixAllSafe";
const UNSAFE: &str = "source.agnix.fixAllUnsafe";

/// Open `text` as `name` and return it as the one action of `kind` leaves it.
fn fix_all(name: &str, text: &str, kind: &str) -> String {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join(name));
    let mut editor = start(&root);
    editor.open(&uri, text);
    let actions = source_actions(&mut editor, &uri, &[kind]);
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], kind);
    apply_all(text, &uri, 1, &actions[0])
}

const RULE: &str = "---\ndescription: TS rules\nfoo: 1\nbar: 2\nglobs: \"**/*.ts\"\nalwaysApply: false\n---\n# Rules\nUse strict mode.\n";

/// Applied one after the other, the second of these fixes deletes `globs`,
/// because the first one moved the lines.
#[test]
fn fix_all_removes_both_unknown_keys_and_nothing_else() {
    assert_eq!(
        fix_all(".cursor/rules/ts.mdc", RULE, SAFE),
        RULE.replace("foo: 1\nbar: 2\n", "")
    );
}

/// The fixes for these two fields are alternatives. Each one creates the
/// `metadata` block, so both together would create it twice.
#[test]
fn fix_all_takes_one_fix_of_a_group() {
    let skill = "---\nname: my-skill\ndescription: Use when testing the skill\nversion: 1.0.0\nauthor: me\n---\n# Skill\n\nDo it.\n";
    for kind in [ON_SAVE, SAFE] {
        let fixed = fix_all(".cursor/skills/my-skill/SKILL.md", skill, kind);
        assert_ne!(fixed, skill);
        for once in ["metadata:", "version: 1.0.0", "author: me"] {
            assert_eq!(fixed.matches(once).count(), 1, "{once} in:\n{fixed}");
        }
    }
}

/// Both closing tags go to the end of the file, the inner one first. The edits
/// start on the last line: Neovim before 0.12 adds an empty line otherwise.
#[test]
fn fix_all_closes_nested_tags_in_order() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let text = "# Project\n\n<outer>\n<inner>\n";
    let mut editor = start(&root);
    editor.open(&uri, text);
    let actions = source_actions(&mut editor, &uri, &[UNSAFE]);
    let edits = &actions[0]["edit"]["documentChanges"][0]["edits"];
    for edit in edits.as_array().unwrap() {
        assert_eq!(edit["range"]["start"]["line"], 3, "{edits}");
    }
    assert_eq!(
        apply_all(text, &uri, 1, &actions[0]),
        format!("{text}</inner>\n</outer>\n")
    );
}

/// The text can change before the client has diagnostics for it.
#[test]
fn fix_all_fixes_the_current_text() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join(".cursor/rules/ts.mdc"));
    let mut editor = start(&root);
    editor.open(&uri, RULE);
    let text = RULE.replace("TS rules", "דגש TS rules for the web client");
    editor.change(&uri, 2, &text);
    let actions = source_actions(&mut editor, &uri, &[SAFE]);
    assert_eq!(
        apply_all(&text, &uri, 2, &actions[0]),
        text.replace("foo: 1\nbar: 2\n", "")
    );
}

/// An answer can arrive after the user typed on. A client that applies edits
/// without a look at the version would delete parts of the new text, so it
/// gets no fix for the whole document. Neovim before 0.13 can open a document
/// as version 0 and does not check that one.
#[test]
fn a_fix_for_the_whole_document_needs_a_client_that_checks_versions() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join(".cursor/rules/ts.mdc"));
    let all = [ON_SAVE, SAFE, UNSAFE, "source"];

    let mut unchecked = Editor::start(&file_uri(&root));
    unchecked.open(&uri, RULE);
    assert_eq!(source_actions(&mut unchecked, &uri, &all), [] as [Value; 0]);
    // Single fixes are still there, as before.
    assert!(unchecked.wait_until(&uri, |shown| shown.has("CUR-005")));
    let shown = unchecked.shown(&uri).diagnostics;
    let fixed = fixed_texts(&mut unchecked, &uri, 2, &shown, RULE);
    assert_eq!(fixed, [RULE.replace("foo: 1\n", "")]);

    let mut editor = start(&root);
    editor.notify(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "markdown", "version": 0, "text": RULE}}),
    );
    assert_eq!(source_actions(&mut editor, &uri, &all), [] as [Value; 0]);
    editor.change(&uri, 3, RULE);
    let actions = source_actions(&mut editor, &uri, &[SAFE]);
    assert_eq!(
        apply_all(RULE, &uri, 3, &actions[0]),
        RULE.replace("foo: 1\nbar: 2\n", "")
    );
}

#[test]
fn a_quick_fix_names_the_version_it_is_for() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join(".cursor/rules/ts.mdc"));
    let mut editor = start(&root);
    editor.open(&uri, RULE);
    assert!(editor.wait_until(&uri, |shown| shown.has("CUR-005")));
    let diagnostics = editor.shown(&uri).diagnostics;
    let actions = editor.request(
        "textDocument/codeAction",
        json!({
            "textDocument": {"uri": uri},
            "range": {"start": {"line": 2, "character": 0}, "end": {"line": 2, "character": 0}},
            "context": {"diagnostics": diagnostics}
        }),
    );
    assert_eq!(
        apply_all(RULE, &uri, 1, &actions[0]),
        RULE.replace("foo: 1\n", "")
    );
}

/// People run `source.fixAll` on save for all their linters. A mistyped key
/// must not go with its value while nobody looks.
#[test]
fn fix_all_on_save_deletes_nothing() {
    for (name, text) in [
        (
            ".cursor/rules/ts.mdc",
            "---\ndescription: TS rules\nglob: \"src/**\"\nalwaysApply: false\n---\n# Rules\nUse strict mode.\n",
        ),
        (
            ".github/instructions/ts.instructions.md",
            "---\napplyto: \"src/**\"\napplyTo: \"**/*.ts\"\n---\n# Rules\nUse strict mode.\n",
        ),
    ] {
        let (_dir, root) = workspace();
        let uri = file_uri(&root.join(name));
        let mut editor = start(&root);
        editor.open(&uri, text);
        for on_save in ["source.fixAll", ON_SAVE] {
            let actions = source_actions(&mut editor, &uri, &[on_save]);
            assert_eq!(actions, [] as [Value; 0], "{on_save} in {name}");
        }
        let safe = source_actions(&mut editor, &uri, &[SAFE]);
        let fixed = apply_all(text, &uri, 1, &safe[0]);
        let key = text.lines().find(|line| line.contains("src/**")).unwrap();
        assert_eq!(fixed, text.replace(&format!("{key}\n"), ""));
    }

    // What it does fix, next to a key it leaves alone.
    let text = RULE
        .replace("bar: 2\n", "")
        .replace("alwaysApply: false", "alwaysApply: \"false\"");
    assert_eq!(
        fix_all(".cursor/rules/ts.mdc", &text, ON_SAVE),
        text.replace("\"false\"", "false")
    );
}

/// Editors run `source.fixAll` on save, so a fix that needs a review has a
/// kind of its own.
#[test]
fn fix_all_on_save_leaves_out_fixes_to_review() {
    let (_dir, root) = workspace();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let text = "# Project\n\n<unclosed>\n";
    let mut editor = start(&root);
    editor.open(&uri, text);

    let kinds = |actions: Vec<Value>| -> Vec<Value> {
        actions
            .iter()
            .map(|action| action["kind"].clone())
            .collect()
    };
    for on_save in ["source.fixAll", ON_SAVE, SAFE] {
        let offered = kinds(source_actions(&mut editor, &uri, &[on_save]));
        assert_eq!(offered, Vec::<Value>::new(), "{on_save}");
    }
    assert_eq!(
        kinds(source_actions(&mut editor, &uri, &[UNSAFE])),
        [UNSAFE]
    );

    // A quick fix is not a source action, and the other way round.
    assert!(editor.wait_until(&uri, |shown| shown.has("XML-001")));
    let diagnostics = editor.shown(&uri).diagnostics;
    let mut offered = |only: Value| {
        let mut context = json!({"diagnostics": diagnostics});
        if !only.is_null() {
            context["only"] = only;
        }
        let actions = editor.request(
            "textDocument/codeAction",
            json!({
                "textDocument": {"uri": uri},
                "range": {"start": {"line": 0, "character": 0}, "end": {"line": 9, "character": 0}},
                "context": context
            }),
        );
        kinds(actions.as_array().cloned().unwrap_or_default())
    };
    assert_eq!(offered(json!(null)), ["quickfix"]);
    assert_eq!(offered(json!(["quickfix"])), ["quickfix"]);
    assert_eq!(offered(json!(["source.agnix"])), [UNSAFE]);
    // Editors can run these on save too.
    assert_eq!(offered(json!(["source"])), Vec::<Value>::new());
    assert_eq!(offered(json!([""])), ["quickfix"]);
}

#[test]
fn fix_all_titles_follow_the_locale() {
    let (_dir, root) = workspace();
    std::fs::write(root.join(".agnix.toml"), "locale = \"es\"\n").unwrap();
    let uri = file_uri(&root.join("CLAUDE.md"));
    let mut editor = start(&root);
    editor.open(&uri, "# Project\n\n<unclosed>\n");
    let actions = source_actions(&mut editor, &uri, &[UNSAFE]);
    let title = actions[0]["title"].as_str().unwrap();
    assert!(title.starts_with("Aplicar todas"), "{title}");
}
