//! The input side of the stdio transport, which decides when the server ends.
//!
//! tower-lsp keeps reading stdin after the `exit` notification, so an editor
//! that keeps the pipe open keeps the server running. Here the input ends with
//! that notification.

use std::borrow::Cow;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

/// Copy messages from `input` to `output` until the `exit` notification has
/// passed or one side closes. Returns whether a `shutdown` request came first.
pub(crate) async fn forward_until_exit(
    input: impl AsyncRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> bool {
    let mut input = BufReader::new(input);
    let mut shut_down = false;
    let mut length: u64 = 0;
    loop {
        let mut chunk = Vec::new();
        match input.read_until(b'\n', &mut chunk).await {
            Ok(0) | Err(_) => return shut_down,
            Ok(_) => {}
        }
        let mut exit = false;
        if chunk.trim_ascii().is_empty() {
            // The empty line after the headers: the message follows.
            let headers = chunk.len();
            if (&mut input)
                .take(length)
                .read_to_end(&mut chunk)
                .await
                .is_err()
            {
                return shut_down;
            }
            length = 0;
            match method(&chunk[headers..]).as_deref() {
                Some("shutdown") => shut_down = true,
                Some("exit") => exit = true,
                _ => {}
            }
        } else if let Some(value) = chunk.strip_prefix(b"Content-Length:") {
            length = std::str::from_utf8(value)
                .ok()
                .and_then(|value| value.trim().parse().ok())
                .unwrap_or(0);
        }
        if output.write_all(&chunk).await.is_err() || exit {
            return shut_down;
        }
    }
}

fn method(message: &[u8]) -> Option<Cow<'_, str>> {
    #[derive(serde::Deserialize)]
    struct Message<'a> {
        #[serde(borrow)]
        method: Option<Cow<'a, str>>,
    }
    serde_json::from_slice::<Message>(message).ok()?.method
}
