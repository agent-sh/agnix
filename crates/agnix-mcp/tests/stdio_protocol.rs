//! Exercise the packaged server's actual JSON-RPC framing and SDK transport.

use serde_json::{Value, json};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::task::JoinHandle;
use tokio::time::timeout;

// Bound responses and EOF shutdown even when a transport regression hangs.
const IO_TIMEOUT: Duration = Duration::from_secs(30);
// rmcp 3.6's default counts the complete frame, including its newline.
const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

struct Peer {
    child: Child,
    input: Option<ChildStdin>,
    output: Lines<BufReader<ChildStdout>>,
    stderr: JoinHandle<String>,
    project: tempfile::TempDir,
}

impl Peer {
    async fn start() -> Self {
        Self::start_in("").await
    }

    /// Start the server in `folder` of the project.
    async fn start_in(folder: &str) -> Self {
        // Allows the same integration cases to establish before/after proof
        // against a previously released binary, without changing the server.
        let binary = std::env::var_os("AGNIX_MCP_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_agnix-mcp").into());
        let project = tempfile::tempdir().unwrap();
        let working_dir = project.path().join(folder);
        std::fs::create_dir_all(&working_dir).unwrap();
        let mut child = Command::new(binary)
            .current_dir(working_dir)
            .env("RUST_LOG", "warn")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let stdout = child.stdout.take().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        let output = BufReader::new(stdout).lines();
        let stderr = tokio::spawn(async move {
            let mut text = String::new();
            stderr.read_to_string(&mut text).await.unwrap();
            text
        });
        let mut peer = Self {
            child,
            input,
            output,
            stderr,
            project,
        };
        peer.send(json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05", "capabilities": {},
                "clientInfo": {"name": "agnix-stdio-test", "version": "1"}
            }
        }))
        .await;
        let initialized = peer.next().await;
        assert_eq!(initialized["id"], 1);
        assert_eq!(initialized["result"]["serverInfo"]["name"], "agnix");
        peer.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .await;
        peer
    }

    async fn send(&mut self, value: Value) {
        self.send_raw(&serde_json::to_vec(&value).unwrap()).await;
    }

    async fn send_raw(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().unwrap();
        timeout(IO_TIMEOUT, async {
            input.write_all(bytes).await.unwrap();
            input.write_all(b"\n").await.unwrap();
            input.flush().await.unwrap();
        })
        .await
        .expect("server stopped reading stdin");
    }

    async fn next(&mut self) -> Value {
        let line = timeout(IO_TIMEOUT, self.output.next_line())
            .await
            .expect("server response timed out")
            .unwrap()
            .expect("server closed stdout before responding");
        serde_json::from_str(&line).unwrap()
    }

    async fn tools_result(&mut self, id: i64) {
        let response = self.next().await;
        assert_eq!(response["id"], id, "{response}");
        let tools = response["result"]["tools"].as_array().unwrap();
        for name in [
            "validate_file",
            "validate_project",
            "get_rules",
            "get_rule_docs",
        ] {
            assert!(tools.iter().any(|tool| tool["name"] == name), "{response}");
        }
    }

    /// Run a validation tool on `arguments` and return its result.
    async fn report(&mut self, id: i64, tool: &str, arguments: Value) -> Value {
        self.send(json!({"jsonrpc":"2.0", "id":id, "method":"tools/call",
            "params":{"name":tool, "arguments":arguments}}))
            .await;
        let response = self.next().await;
        assert_eq!(response["id"], id, "{response}");
        assert_ne!(response["result"]["isError"], true, "{response}");
        let text = response["result"]["content"][0]["text"].as_str().unwrap();
        serde_json::from_str(text).unwrap()
    }

    /// Run a validation tool on `arguments` and return the rules it reports.
    async fn reported_rules(&mut self, id: i64, tool: &str, arguments: Value) -> Vec<String> {
        let report = self.report(id, tool, arguments).await;
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|diagnostic| diagnostic["rule"].as_str().unwrap().to_string())
            .collect()
    }

    async fn finish(mut self) -> String {
        // Closing the client pipe must terminate the initialized server.
        self.input.take();
        // Replies can arrive out of order. Drain through EOF while waiting so
        // a delayed reply to a rejected frame cannot escape the assertions.
        let (status, remaining) = timeout(IO_TIMEOUT, async {
            tokio::join!(self.child.wait(), async {
                let mut remaining = Vec::new();
                while let Some(line) = self.output.next_line().await.unwrap() {
                    remaining.push(serde_json::from_str::<Value>(&line).unwrap());
                }
                remaining
            })
        })
        .await
        .expect("server did not close its pipes after stdin EOF");
        assert!(status.unwrap().success());
        assert!(
            remaining.iter().all(|message| message.get("id").is_none()),
            "unexpected delayed responses: {remaining:?}"
        );
        timeout(IO_TIMEOUT, self.stderr).await.unwrap().unwrap()
    }
}

#[tokio::test]
async fn stdio_handshake_tools_and_integral_float_ids() {
    let mut peer = Peer::start().await;
    peer.send_raw(br#"{"jsonrpc":"2.0","id":2.0,"method":"tools/list"}"#)
        .await;
    peer.tools_result(2).await;
    peer.send_raw(br#"{"jsonrpc":"2.0","id":3e1,"method":"tools/list"}"#)
        .await;
    peer.tools_result(30).await;
    peer.send(json!({"jsonrpc":"2.0", "id":4, "method":"tools/call",
        "params":{"name":"get_rule_docs", "arguments":{"rule_id":"AS-004"}}}))
        .await;
    let response = peer.next().await;
    assert_eq!(response["id"], 4);
    assert_ne!(response["result"]["isError"], true);
    assert!(!response["result"]["content"].as_array().unwrap().is_empty());
    peer.finish().await;
}

#[tokio::test]
async fn stdio_rejects_conflicting_fields_and_recovers() {
    let mut peer = Peer::start().await;
    peer.send(json!({"jsonrpc":"2.0", "id":5, "method":"tools/list", "result":{}}))
        .await;
    let response = peer.next().await;
    assert_eq!(response["error"]["code"], -32600, "{response}");
    assert!(response["id"].is_null(), "{response}");
    peer.send(json!({"jsonrpc":"2.0", "id":6, "method":"tools/list"}))
        .await;
    peer.tools_result(6).await;
    peer.finish().await;
}

fn tools_frame(id: i64, line_bytes: usize) -> Vec<u8> {
    let mut value = json!({"jsonrpc":"2.0", "id":id, "method":"tools/list",
        "params":{"_meta":{"payload":""}}});
    let overhead = serde_json::to_vec(&value).unwrap().len() + 1;
    value["params"]["_meta"]["payload"] = Value::String("x".repeat(line_bytes - overhead));
    let frame = serde_json::to_vec(&value).unwrap();
    assert_eq!(frame.len() + 1, line_bytes);
    frame
}

#[tokio::test]
async fn stdio_bounds_lines_and_recovers_before_eof() {
    let mut peer = Peer::start().await;
    peer.send_raw(&tools_frame(7, MAX_LINE_BYTES)).await;
    peer.tools_result(7).await;
    peer.send_raw(&tools_frame(8, MAX_LINE_BYTES + 1)).await;
    // rmcp 3.12.1 answers an oversized request with its ID instead of
    // dropping the line, so the client is not left waiting for a reply.
    let rejected = peer.next().await;
    assert_eq!(rejected["id"], 8, "{rejected}");
    assert_eq!(rejected["error"]["code"], -32600, "{rejected}");
    peer.send(json!({"jsonrpc":"2.0", "id":9, "method":"tools/list"}))
        .await;
    peer.tools_result(9).await;
    let stderr = peer.finish().await;
    assert!(
        stderr.contains("Incoming message exceeded the maximum line length, discarding it"),
        "{stderr}"
    );
}

/// A team turns a rule off in `.agnix.toml`, and the CLI and the editors obey.
/// An agent that asks the MCP server has to get the same answer.
#[tokio::test]
async fn validation_follows_the_project_config() {
    let mut peer = Peer::start().await;
    let root = peer.project.path().to_path_buf();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n\n<unclosed>\n").unwrap();
    let calls = [
        ("validate_project", json!({"path": "."})),
        ("validate_file", json!({"path": "CLAUDE.md"})),
    ];
    for (tool, arguments) in &calls {
        let rules = peer.reported_rules(10, tool, arguments.clone()).await;
        assert!(rules.contains(&"XML-001".to_string()), "{tool}: {rules:?}");
    }

    std::fs::write(
        root.join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"XML-001\"]\n",
    )
    .unwrap();
    for (tool, arguments) in &calls {
        let rules = peer.reported_rules(11, tool, arguments.clone()).await;
        assert!(
            !rules.contains(&"XML-001".to_string()),
            "{tool} reports a rule the project disabled: {rules:?}"
        );
    }
    peer.finish().await;
}

/// `tools` in the project config applies until a call names its own tools.
#[tokio::test]
async fn validation_uses_the_configured_tools_unless_a_call_names_some() {
    let mut peer = Peer::start().await;
    let root = peer.project.path().to_path_buf();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n\nSee @missing.md\n").unwrap();
    std::fs::write(root.join(".agnix.toml"), "tools = [\"cursor\"]\n").unwrap();
    let claude_rule = "CC-MEM-001".to_string();

    let named = json!({"path": "CLAUDE.md", "tools": ["claude-code"]});
    let rules = peer.reported_rules(12, "validate_file", named).await;
    assert!(rules.contains(&claude_rule), "{rules:?}");

    let unnamed = json!({"path": "CLAUDE.md"});
    let rules = peer.reported_rules(13, "validate_file", unnamed).await;
    assert!(
        !rules.contains(&claude_rule),
        "a Claude Code rule is reported for a project that lints for Cursor: {rules:?}"
    );
    peer.finish().await;
}

/// The patterns of a linked `.agnix.toml` are relative to the folder that
/// holds the link, as they are for the CLI, and imports resolve from there.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_project_config_keeps_the_root_of_its_folder() {
    let mut peer = Peer::start().await;
    let root = peer.project.path().to_path_buf();
    for folder in ["config", "docs", "vendor"] {
        std::fs::create_dir(root.join(folder)).unwrap();
    }
    std::fs::write(
        root.join("config/agnix.toml"),
        "exclude = [\"vendor/**\"]\n",
    )
    .unwrap();
    std::os::unix::fs::symlink("config/agnix.toml", root.join(".agnix.toml")).unwrap();
    std::fs::write(root.join("docs/x.md"), "# X\n").unwrap();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n\nSee @docs/x.md\n").unwrap();
    std::fs::write(root.join("vendor/CLAUDE.md"), "# Vendored\n").unwrap();

    let report = peer
        .report(20, "validate_project", json!({"path": "."}))
        .await;
    assert_eq!(report["files_checked"], 1, "{report}");
    let arguments = json!({"path": "CLAUDE.md"});
    let rules = peer.reported_rules(21, "validate_file", arguments).await;
    assert!(!rules.contains(&"CC-MEM-001".to_string()), "{rules:?}");
    peer.finish().await;
}

/// A shared base often sits next to the project, outside the folder the server
/// runs in. It applies, but no error quotes it: a client may only read the
/// server's folder.
#[tokio::test]
async fn a_base_config_outside_the_working_directory_applies_unquoted() {
    let mut peer = Peer::start_in("app").await;
    let outer = peer.project.path().to_path_buf();
    std::fs::write(outer.join("app/CLAUDE.md"), "# Project\n\n<unclosed>\n").unwrap();
    std::fs::write(
        outer.join("app/.agnix.toml"),
        "extend = \"../base.agnix.toml\"\n",
    )
    .unwrap();
    let base = outer.join("base.agnix.toml");
    std::fs::write(&base, "[rules]\ndisabled_rules = [\"XML-001\"]\n").unwrap();
    let arguments = json!({"path": "CLAUDE.md"});
    let rules = peer
        .reported_rules(22, "validate_file", arguments.clone())
        .await;
    assert!(!rules.contains(&"XML-001".to_string()), "{rules:?}");

    // Not TOML, a value of the wrong type, and no file at all.
    for content in [
        Some("private-value\n"),
        Some("severity = \"private-value\"\n"),
        None,
    ] {
        match content {
            Some(content) => std::fs::write(&base, content).unwrap(),
            None => std::fs::remove_file(&base).unwrap(),
        }
        peer.send(json!({"jsonrpc":"2.0", "id":23, "method":"tools/call",
            "params":{"name":"validate_file", "arguments":arguments}}))
            .await;
        let response = peer.next().await;
        assert_eq!(response["error"]["code"], -32602, "{response}");
        let message = response["error"]["message"].as_str().unwrap();
        // Windows resolves the `..` in a canonical path.
        let named = if cfg!(windows) {
            "base.agnix.toml"
        } else {
            "../base.agnix.toml"
        };
        assert!(message.contains(named), "{message}");
        assert!(message.contains("agnix on the command line"), "{message}");
        assert!(!message.contains("private-value"), "{message}");
    }
    peer.finish().await;
}

/// The CLI would apply a config above the server's folder. The server does not
/// read it, so the result has to name it.
#[tokio::test]
async fn a_config_above_the_working_directory_is_named_in_the_result() {
    let mut peer = Peer::start_in("packages/app").await;
    let outer = peer.project.path().to_path_buf();
    std::fs::write(outer.join("packages/app/CLAUDE.md"), "# Project\n").unwrap();
    std::fs::write(outer.join(".agnix.toml"), "tools = [\"cursor\"]\n").unwrap();
    let calls = [
        ("validate_project", json!({"path": "."})),
        ("validate_file", json!({"path": "CLAUDE.md"})),
    ];
    for (tool, arguments) in &calls {
        let report = peer.report(24, tool, arguments.clone()).await;
        let note = report["note"].as_str().unwrap_or_default();
        assert!(note.contains("../../.agnix.toml"), "{tool}: {report}");
    }

    // A config of its own applies, and a repository ends the search.
    let config = outer.join("packages/app/.agnix.toml");
    std::fs::write(&config, "").unwrap();
    let report = peer.report(25, calls[0].0, calls[0].1.clone()).await;
    assert!(report.get("note").is_none(), "{report}");
    std::fs::remove_file(config).unwrap();
    std::fs::create_dir(outer.join("packages/app/.git")).unwrap();
    let report = peer.report(26, calls[0].0, calls[0].1.clone()).await;
    assert!(report.get("note").is_none(), "{report}");
    peer.finish().await;
}

/// A config that does not load is reported to the client. Falling back to the
/// defaults would return findings the project turned off.
#[tokio::test]
async fn a_broken_project_config_is_an_error_the_client_can_read() {
    let mut peer = Peer::start().await;
    let root = peer.project.path().to_path_buf();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n").unwrap();
    std::fs::write(
        root.join(".agnix.toml"),
        "[rules]\ndisabled_rules = [\"XML-001\"\n",
    )
    .unwrap();
    for (tool, path) in [("validate_project", "."), ("validate_file", "CLAUDE.md")] {
        peer.send(json!({"jsonrpc":"2.0", "id":14, "method":"tools/call",
            "params":{"name":tool, "arguments":{"path":path}}}))
            .await;
        let response = peer.next().await;
        assert_eq!(response["error"]["code"], -32602, "{response}");
        let message = response["error"]["message"].as_str().unwrap();
        assert!(message.contains("'.agnix.toml'"), "{message}");
        assert!(message.contains("line 2"), "{message}");
    }
    peer.finish().await;
}

/// Without this an agent reads "0 errors" for a file nobody looked at.
#[tokio::test]
async fn validate_file_says_when_it_did_not_validate() {
    let mut peer = Peer::start().await;
    let root = peer.project.path().to_path_buf();
    std::fs::create_dir(root.join("docs")).unwrap();
    std::fs::write(root.join("notes.txt"), "notes\n").unwrap();
    std::fs::write(root.join("CLAUDE.md"), "# Project\n").unwrap();

    let report = peer
        .report(15, "validate_file", json!({"path": "CLAUDE.md"}))
        .await;
    assert_eq!(report["files_checked"], 1, "{report}");
    assert!(report.get("skipped").is_none(), "{report}");

    std::fs::write(
        root.join(".agnix.toml"),
        "[files]\nexclude = [\"CLAUDE.md\"]\n",
    )
    .unwrap();
    for (path, reason) in [
        ("notes.txt", "no rules for this kind of file"),
        ("CLAUDE.md", "exclude"),
        ("docs", "Use validate_project"),
    ] {
        let report = peer
            .report(16, "validate_file", json!({"path": path}))
            .await;
        assert_eq!(report["files_checked"], 0, "{report}");
        let skipped = report["skipped"].as_str().unwrap_or_default();
        assert!(skipped.contains(reason), "{path}: {report}");
    }

    // Both exclude lists hide a file, as they do in the CLI.
    std::fs::create_dir(root.join("vendor")).unwrap();
    std::fs::write(root.join("vendor/CLAUDE.md"), "Read @no.md\n").unwrap();
    for config in [
        "exclude = [\"vendor/**\"]\n",
        "[files]\nexclude = [\"vendor/**\"]\n",
    ] {
        std::fs::write(root.join(".agnix.toml"), config).unwrap();
        let report = peer
            .report(17, "validate_file", json!({"path": "vendor/CLAUDE.md"}))
            .await;
        assert_eq!(report["files_checked"], 0, "{config}: {report}");
        let skipped = report["skipped"].as_str().unwrap_or_default();
        assert!(skipped.contains("exclude"), "{config}: {report}");
    }

    // A link counts where it lies, not where it leads.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("vendor/CLAUDE.md", root.join("AGENTS.md")).unwrap();
        for config in [
            "exclude = [\"vendor/**\"]\n",
            "[files]\nexclude = [\"vendor/**\"]\n",
        ] {
            std::fs::write(root.join(".agnix.toml"), config).unwrap();
            let report = peer
                .report(18, "validate_file", json!({"path": "AGENTS.md"}))
                .await;
            assert_eq!(report["files_checked"], 1, "{config}: {report}");
        }
    }
    peer.finish().await;
}
