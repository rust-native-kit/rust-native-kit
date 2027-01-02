//! Optional process-level measurement for standalone lifecycle probes.
pub fn sample(tag: &str, n: usize) {
    if std::env::var_os("RNKIT_REPORT_RSS").is_none() {
        return;
    }
    #[cfg(target_os = "macos")]
    let output = std::process::Command::new("/bin/ps")
        .args(["-p", &std::process::id().to_string(), "-o", "rss="])
        .output();
    #[cfg(windows)]
    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "[int64]((Get-Process -Id {}).WorkingSet64 / 1024)",
                std::process::id()
            ),
        ])
        .output();
    #[cfg(any(target_os = "macos", windows))]
    {
        let output = output.expect("sample only this test process");
        assert!(output.status.success(), "{:?}", output.stderr);
        let kib = std::str::from_utf8(&output.stdout)
            .unwrap()
            .trim()
            .parse::<usize>()
            .unwrap();
        eprintln!("{tag} cycles={n} rss_kib={kib}");
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    eprintln!("{tag} cycles={n}");
}
