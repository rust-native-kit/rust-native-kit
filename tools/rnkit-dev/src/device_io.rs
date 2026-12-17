//! A simulator or a disconnected Android device can leave a command stuck
//! with both pipes open. Keep the CLI interruptible even in that case.
use super::watch;
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::File,
    io::{Read, Seek, Write},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

fn read(mut file: File) -> Result<Vec<u8>> {
    // A full device list can be larger than a single inspector reply.
    const MAX: u64 = 4 * 1024 * 1024;
    file.rewind()?;
    let mut bytes = Vec::new();
    file.take(MAX + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= MAX as usize,
        "device command returned too much data"
    );
    Ok(bytes)
}

pub(super) fn capture(
    command: &mut Command,
    input: Option<&[u8]>,
    timeout: Duration,
) -> Result<Output> {
    let program = command.get_program().to_owned();
    // Anonymous files cannot block while the child is printing. They also
    // avoid waiting forever for an inherited pipe in an adb server process.
    let stdout = tempfile::tempfile()?;
    let stderr = tempfile::tempfile()?;
    let stdin = if let Some(data) = input {
        let mut file = tempfile::tempfile()?;
        file.write_all(data)?;
        file.rewind()?;
        file.into()
    } else {
        Stdio::null()
    };
    let mut child = command
        .stdin(stdin)
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()
        .with_context(|| format!("cannot run {program:?}"))?;
    let start = Instant::now();
    let mut delay = Duration::from_millis(1);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if !watch::interrupted() && start.elapsed() < timeout => {
                thread::sleep(delay.min(timeout.saturating_sub(start.elapsed())));
                delay = (delay * 2).min(Duration::from_millis(16));
            }
            status => {
                let _ = child.kill();
                let _ = child.wait();
                status?;
                if watch::interrupted() {
                    bail!("{program:?} interrupted");
                }
                bail!(
                    "{program:?} did not respond within {timeout:?}. Check the selected device and try again."
                );
            }
        }
    };
    Ok(Output {
        status,
        stdout: read(stdout)?,
        stderr: read(stderr)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_helper() {
        match std::env::var("RNKIT_TEST_DEVICE_IO").as_deref() {
            Ok("hang") => thread::sleep(Duration::from_secs(20)),
            Ok("read") => {
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).unwrap();
                println!("echo {s}");
                eprintln!("separate");
            }
            _ => {}
        }
    }
    fn helper(mode: &str) -> Command {
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.env("RNKIT_TEST_DEVICE_IO", mode).args([
            "--exact",
            "device_io::tests::device_helper",
            "--nocapture",
        ]);
        cmd
    }
    #[test]
    fn times_out_and_reaps_unresponsive_tool() {
        let start = Instant::now();
        let err = capture(&mut helper("hang"), None, Duration::from_millis(130)).unwrap_err();
        assert!(err.to_string().contains("did not respond"));
        assert!(start.elapsed() < Duration::from_secs(8));
    }
    #[test]
    fn transfers_unicode_and_preserves_stderr() {
        let result = capture(
            &mut helper("read"),
            Some("페이지".as_bytes()),
            Duration::from_secs(12),
        )
        .unwrap();
        assert!(result.status.success());
        assert!(
            String::from_utf8(result.stdout)
                .unwrap()
                .contains("echo 페이지")
        );
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("separate")
        );
    }
}
