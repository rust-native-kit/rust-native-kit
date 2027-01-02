use super::*;

pub(super) fn llvm() -> Result<PathBuf> {
    let dir = env::var_os("LLVM_MINGW_PREFIX")
        .context("set LLVM_MINGW_PREFIX to an LLVM-MinGW UCRT installation")?;
    Ok(PathBuf::from(dir).canonicalize()?)
}
pub(super) fn windows(command: &mut Command, dest: &Path) -> Result<()> {
    let sdk = llvm()?;
    let bin = sdk.join("bin");
    let mut paths = vec![bin.clone()];
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    command.env("PATH", env::join_paths(paths)?).env(
        "CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER",
        bin.join("x86_64-w64-mingw32-clang"),
    );
    let native = dest.join("static");
    fs::create_dir_all(&native)?;
    let runtime = native.join("libunwind.a");
    if !runtime.is_file() {
        fs::copy(sdk.join("x86_64-w64-mingw32/lib/libunwind.a"), &runtime)?;
    }
    // Use an encoded flag per argument so paths with spaces work on macOS.
    // The --target selection keeps them off host build scripts and macros.
    let mut flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_else(|_| {
        env::var("RUSTFLAGS")
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("\x1f")
    });
    if !flags.is_empty() {
        flags.push('\x1f');
    }
    flags.push_str(&format!(
        "-Lnative={}\x1f-lstatic=unwind\x1f-Cstrip=symbols",
        native.display()
    ));
    command.env("CARGO_ENCODED_RUSTFLAGS", flags);
    Ok(())
}
pub(super) fn bundle(cfg: &Config, products: &Path, stage: &Path) -> Result<PathBuf> {
    let path = stage.join(format!("{}.exe", cfg.bin()));
    fs::copy(products.join(path.file_name().unwrap()), &path)?;
    if !cfg!(windows) {
        let sdk = llvm()?;
        let check = Command::new(sdk.join("bin/llvm-objdump"))
            .arg("-p")
            .arg(&path)
            .output()?;
        ensure!(check.status.success(), "failed to inspect Windows binary");
        let listing = String::from_utf8_lossy(&check.stdout).to_ascii_lowercase();
        ensure!(
            listing.contains("coff-x86-64"),
            "not a Windows x64 executable"
        );
        for line in listing.lines().filter(|l| l.contains("dll name:")) {
            ensure!(
                !["libunwind", "libc++", "libgcc"]
                    .iter()
                    .any(|s| line.contains(s)),
                "non-system runtime dependency {line}"
            );
        }
        fs::write(stage.join("imports.txt"), &check.stdout)?;
        fs::copy(sdk.join("LICENSE.TXT"), stage.join("LLVM-LICENSE.txt"))?;
    }
    Ok(path)
}
