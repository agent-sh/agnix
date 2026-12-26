//! A small editor: it speaks LSP over the stdio of the built server and keeps
//! what the server publishes.
#![allow(dead_code)] // Each test module uses a part of it.

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

/// How long to wait for something the server is expected to do.
const PATIENCE: Duration = Duration::from_secs(5);

pub struct Editor {
    server: Child,
    input: Option<ChildStdin>,
    messages: Receiver<Value>,
    /// The last list published for each URI.
    published: HashMap<String, Value>,
    /// What the server asked the editor for, such as watching files.
    pub asked: Vec<Value>,
    /// The messages the server showed to the user.
    pub told: Vec<String>,
    last_id: i64,
}

impl Editor {
    /// Start the server and open `root_uri` as the workspace.
    pub fn start(root_uri: &str) -> Self {
        Self::start_with(root_uri, json!({}))
    }

    /// Start as an editor with these client capabilities.
    pub fn start_with(root_uri: &str, capabilities: Value) -> Self {
        let mut server = Command::new(env!("CARGO_BIN_EXE_agnix-lsp"))
            .env("AGNIX_LOCALE", "en")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let input = server.stdin.take();
        let mut output = BufReader::new(server.stdout.take().unwrap());
        let (sender, messages) = channel();
        std::thread::spawn(move || {
            while let Some(message) = read_message(&mut output) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        let mut editor = Self {
            server,
            input,
            messages,
            published: HashMap::new(),
            asked: Vec::new(),
            told: Vec::new(),
            last_id: 0,
        };
        editor.request(
            "initialize",
            json!({"processId": null, "rootUri": root_uri, "capabilities": capabilities}),
        );
        editor.notify("initialized", json!({}));
        editor
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    /// Ask the server to shut down and wait for the reply. Like VS Code and
    /// Neovim, this sends no `params`.
    pub fn shut_down(&mut self) {
        let id = self.send_shutdown().unwrap();
        self.reply(id, "shutdown");
    }

    /// Send `shutdown` without waiting. A closed pipe is fine: the server may
    /// already be gone.
    pub fn shut_down_again(&mut self) {
        let _ = self.send_shutdown();
    }

    fn send_shutdown(&mut self) -> std::io::Result<i64> {
        self.last_id += 1;
        let id = self.last_id;
        self.try_send(json!({"jsonrpc": "2.0", "id": id, "method": "shutdown"}))?;
        Ok(id)
    }

    pub fn exit(&mut self) {
        self.send(json!({"jsonrpc": "2.0", "method": "exit"}));
    }

    /// Send a request and return its `result`.
    pub fn request(&mut self, method: &str, params: Value) -> Value {
        self.last_id += 1;
        let id = self.last_id;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        self.reply(id, method)
    }

    fn reply(&mut self, id: i64, method: &str) -> Value {
        let deadline = Instant::now() + PATIENCE;
        while let Some(message) = self.receive(deadline) {
            if message["id"] == id && message.get("method").is_none() {
                assert!(message["error"].is_null(), "{method} failed: {message}");
                return message["result"].clone();
            }
        }
        panic!("no reply to {method}");
    }

    pub fn open(&mut self, uri: &str, text: &str) {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "languageId": "markdown", "version": 1, "text": text}}),
        );
    }

    pub fn change(&mut self, uri: &str, version: i32, text: &str) {
        self.notify(
            "textDocument/didChange",
            json!({
                "textDocument": {"uri": uri, "version": version},
                "contentChanges": [{"text": text}]
            }),
        );
    }

    pub fn save(&mut self, uri: &str) {
        self.notify(
            "textDocument/didSave",
            json!({"textDocument": {"uri": uri}}),
        );
    }

    pub fn close(&mut self, uri: &str) {
        self.notify(
            "textDocument/didClose",
            json!({"textDocument": {"uri": uri}}),
        );
    }

    /// Send the settings, as the VS Code extension does.
    pub fn configure(&mut self, settings: Value) {
        self.notify(
            "workspace/didChangeConfiguration",
            json!({"settings": settings}),
        );
    }

    /// Wait until the diagnostics shown for `uri` satisfy `expected`. Returns
    /// whether that happened in time.
    pub fn wait_until(&mut self, uri: &str, expected: impl Fn(&Shown) -> bool) -> bool {
        let deadline = Instant::now() + PATIENCE;
        loop {
            if self.published.contains_key(uri) && expected(&self.shown(uri)) {
                return true;
            }
            if self.receive(deadline).is_none() {
                return false;
            }
        }
    }

    /// Wait until the server has said or asked something that satisfies
    /// `expected`. Returns whether that happened in time.
    pub fn wait_for(&mut self, expected: impl Fn(&Self) -> bool) -> bool {
        let deadline = Instant::now() + PATIENCE;
        while !expected(self) {
            if self.receive(deadline).is_none() {
                return false;
            }
        }
        true
    }

    /// What an editor shows for `uri`: the last list published for it.
    pub fn shown(&self, uri: &str) -> Shown {
        let last = self.published.get(uri);
        Shown {
            version: last.and_then(|list| list["version"].as_i64()),
            diagnostics: last
                .and_then(|list| list["diagnostics"].as_array().cloned())
                .unwrap_or_default(),
        }
    }

    /// Every URI that shows at least one finding of `rule`.
    pub fn uris_showing(&self, rule: &str) -> Vec<String> {
        let mut uris: Vec<String> = self
            .published
            .keys()
            .filter(|uri| self.shown(uri).has(rule))
            .cloned()
            .collect();
        uris.sort();
        uris
    }

    /// Close the pipe to the server, as an editor that quits does.
    pub fn close_input(&mut self) {
        self.input.take();
    }

    /// The server's exit status, or `None` when it is still running at the
    /// end of the wait.
    pub fn exit_status(&mut self, wait: Duration) -> Option<ExitStatus> {
        let deadline = Instant::now() + wait;
        loop {
            if let Some(status) = self.server.try_wait().unwrap() {
                return Some(status);
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn send(&mut self, message: Value) {
        self.try_send(message).unwrap();
    }

    fn try_send(&mut self, message: Value) -> std::io::Result<()> {
        let body = message.to_string();
        let input = self.input.as_mut().unwrap();
        write!(input, "Content-Length: {}\r\n\r\n{body}", body.len())?;
        input.flush()
    }

    fn receive(&mut self, deadline: Instant) -> Option<Value> {
        let left = deadline.saturating_duration_since(Instant::now());
        let message = self.messages.recv_timeout(left).ok()?;
        if message["method"] == "textDocument/publishDiagnostics" {
            let uri = message["params"]["uri"].as_str().unwrap().to_string();
            self.published.insert(uri, message["params"].clone());
        } else if message.get("method").is_some() && message.get("id").is_some() {
            // The server asks for something. Agree.
            self.send(json!({"jsonrpc": "2.0", "id": message["id"], "result": null}));
            self.asked.push(message.clone());
        } else if message["method"] == "window/showMessage" {
            let text = message["params"]["message"].as_str().unwrap();
            self.told.push(text.to_string());
        }
        Some(message)
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

/// The diagnostics an editor shows for one document.
#[derive(Debug)]
pub struct Shown {
    pub version: Option<i64>,
    pub diagnostics: Vec<Value>,
}

impl Shown {
    pub fn has(&self, rule: &str) -> bool {
        self.find(rule).is_some()
    }

    pub fn find(&self, rule: &str) -> Option<&Value> {
        self.diagnostics.iter().find(|d| d["code"] == rule)
    }

    pub fn rules(&self) -> Vec<&str> {
        self.diagnostics
            .iter()
            .filter_map(|d| d["code"].as_str())
            .collect()
    }
}

/// The URI of `path` as the server itself writes it.
pub fn file_uri(path: &Path) -> String {
    tower_lsp::lsp_types::Url::from_file_path(path)
        .unwrap()
        .to_string()
}

/// A workspace whose path has no symbolic link in it.
pub fn workspace() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    (dir, root)
}

fn read_message(output: &mut impl BufRead) -> Option<Value> {
    let mut length = 0;
    loop {
        let mut header = String::new();
        if output.read_line(&mut header).ok()? == 0 {
            return None;
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("Content-Length: ") {
            length = value.parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    output.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}
