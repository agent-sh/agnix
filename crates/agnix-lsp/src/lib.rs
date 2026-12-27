#![allow(clippy::collapsible_if, dead_code)]

//! # agnix-lsp
//!
//! Language Server Protocol implementation for agnix.
//!
//! Provides real-time validation of agent configuration files in editors
//! that support LSP (VS Code, Neovim, Helix, etc.).
//!
//! ## Features
//!
//! - Real-time diagnostics on file open, change, and save
//! - Quick-fix code actions for automatic repairs
//! - Fix-all code actions, `source.fixAll.agnix` for the safe fixes
//! - Hover documentation for configuration fields
//! - Supports all agnix validation rules
//! - Maps agnix diagnostics to LSP diagnostics
//!
//! ## Usage
//!
//! Run the LSP server:
//!
//! ```bash
//! agnix-lsp
//! ```
//!
//! The server communicates over stdin/stdout using the LSP protocol.

rust_i18n::i18n!("locales", fallback = "en");

pub(crate) mod backend;
pub(crate) mod code_actions;
pub(crate) mod completion_provider;
pub(crate) mod diagnostic_mapper;
pub(crate) mod hover_provider;
pub(crate) mod locale;
pub(crate) mod position;
pub(crate) mod stdio;
pub(crate) mod vscode_config;

pub use backend::Backend;
pub use vscode_config::{VsCodeConfig, VsCodeRules, VsCodeSpecs, VsCodeVersions};

use tower_lsp::{LspService, Server};

/// How long the server may still answer once its input has ended. A handler
/// that waits for the editor would otherwise keep it running.
const LAST_REPLIES: std::time::Duration = std::time::Duration::from_secs(1);

/// Start the LSP server.
///
/// This function sets up stdin/stdout communication and runs the server
/// until the `exit` notification or the end of stdin. Locale is initialized
/// from environment variables before the server starts.
///
/// The thread that reads stdin may still be blocked when this returns. End the
/// process with [`std::process::exit`]: dropping the tokio runtime waits for
/// that thread.
///
/// # Errors
///
/// Returns an error if the client ended the session without a `shutdown`
/// request.
pub async fn start_server() -> anyhow::Result<()> {
    // Initialize locale from environment variables (AGNIX_LOCALE > LANG/LC_ALL > system > "en")
    locale::init_from_env();
    tracing::debug!("agnix-lsp locale initialized");

    let (to_server, input) = tokio::io::duplex(64 * 1024);
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(Backend::new);
    tracing::info!("agnix-lsp server ready on stdio");
    let server = Server::new(input, stdout, socket).serve(service);
    tokio::pin!(server);
    let shut_down = tokio::select! {
        shut_down = stdio::forward_until_exit(tokio::io::stdin(), to_server) => shut_down,
        () = &mut server => anyhow::bail!("the server stopped before its input ended"),
    };
    // Returns once the last replies are written.
    let _ = tokio::time::timeout(LAST_REPLIES, server).await;
    anyhow::ensure!(shut_down, "the session ended without a shutdown request");
    Ok(())
}

#[cfg(test)]
mod testability_tests;
