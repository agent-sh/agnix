#[cfg(target_os = "linux")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::io::Write;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && (args[1] == "--version" || args[1] == "-V") {
        println!("agnix-lsp {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    init_tracing();
    tracing::debug!("starting agnix-lsp");

    let code = match agnix_lsp::start_server().await {
        Ok(()) => 0,
        Err(e) => {
            // Stderr may be closed too when the editor is gone.
            let _ = writeln!(std::io::stderr(), "LSP server error: {e}");
            1
        }
    };
    // A return would wait for the thread that reads stdin, for as long as the
    // editor keeps the pipe open.
    std::process::exit(code);
}

fn init_tracing() {
    use tracing_subscriber::{EnvFilter, fmt, prelude::*};

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("agnix_lsp=info,agnix_core=warn"));

    let _ = tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_target(true)
                .with_level(true)
                .with_writer(std::io::stderr),
        )
        .with(filter)
        .try_init();
}
