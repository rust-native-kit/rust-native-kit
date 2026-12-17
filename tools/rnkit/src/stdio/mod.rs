//! Line-delimited JSON only. The server never forwards file reads, shell
//! commands, native selectors or raw eval from the caller.
mod mcp;
mod tools;

use anyhow::{Result, ensure};
use rnkit_build::{Project, Target};
use rnkit_dev::Inspector;
use rnkit_inspect_protocol::{Call, Fault, Reply};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};

const MAX_LINE: usize = 64 * 1024;

fn error(id: Value, code: i32, text: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":text}})
}
fn invoke(manifest: &Path, target: Target, call: &Call) -> Reply {
    let reply = Inspector::connect(manifest, target).and_then(|c| c.request(call));
    reply.unwrap_or_else(|_| {
        Reply::failed(
            Some(call.id.clone()),
            Fault::new(-32013, "HOST_UNAVAILABLE"),
        )
    })
}

/// Tools for a coding assistant. Without a target, each call finds the app
/// that runs.
pub(super) fn assistant(manifest: &Path, target: Option<Target>) -> Result<()> {
    let manifest = manifest.canonicalize()?;
    if let Some(target) = target {
        enabled(&manifest, target)?;
    }
    let mut server = mcp::Server::for_project(manifest, target);
    lines(io::stdin().lock(), io::stdout().lock(), |line| {
        server.handle(line)
    })
}
fn enabled(manifest: &Path, target: Target) -> Result<()> {
    ensure!(
        Project::read(manifest)?.config().targets.contains(&target),
        "Target is not enabled in this project"
    );
    Ok(())
}
pub(super) fn serve(manifest: &Path, target: Target) -> Result<()> {
    let manifest = manifest.canonicalize()?;
    enabled(&manifest, target)?;
    lines(
        io::stdin().lock(),
        io::stdout().lock(),
        |line| match Call::decode(line) {
            Ok(call) => Some(invoke(&manifest, target, &call).encode()),
            Err(fault) => {
                let object: Value = serde_json::from_slice(line).unwrap_or_default();
                if object.get("method").is_some() && object.get("id").is_none() {
                    return None;
                }
                let id = object
                    .get("id")
                    .filter(|id| id.is_number() || id.is_string())
                    .cloned()
                    .unwrap_or_default();
                Some(error(id, fault.code, &fault.message).to_string())
            }
        },
    )
}

// read_line/read_until grow without bound on a missing newline. Drain the
// offending frame first and keep subsequent requests synchronized.
fn lines(
    mut input: impl BufRead,
    mut output: impl Write,
    mut handle: impl FnMut(&[u8]) -> Option<String>,
) -> Result<()> {
    let mut line = Vec::new();
    loop {
        line.clear();
        let mut overflow = false;
        loop {
            let chunk = input.fill_buf()?;
            if chunk.is_empty() {
                if line.is_empty() && !overflow {
                    return Ok(());
                }
                break;
            }
            let end = chunk.iter().position(|b| *b == b'\n');
            let count = end.unwrap_or(chunk.len());
            overflow |= count > MAX_LINE.saturating_sub(line.len());
            if !overflow {
                line.extend_from_slice(&chunk[..count]);
            }
            input.consume(count + usize::from(end.is_some()));
            if end.is_some() {
                break;
            }
        }
        let reply = if overflow {
            Some(error(Value::Null, -32600, "Request too large").to_string())
        } else if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        } else {
            handle(line.trim_ascii_end())
        };
        if let Some(result) = reply {
            writeln!(output, "{result}")?;
            output.flush()?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovers_after_oversize_and_ignores_blank_lines() {
        let mut bytes = vec![b'x'; MAX_LINE * 3];
        bytes.extend_from_slice(b"\r\n \nfirst\r\nlast");
        let mut out = vec![];
        lines(
            io::BufReader::with_capacity(29, &bytes[..]),
            &mut out,
            |s| Some(String::from_utf8_lossy(s).into_owned()),
        )
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().count(), 3);
        assert!(text.contains("Request too large"));
        assert!(text.ends_with("first\nlast\n"));
    }
}
