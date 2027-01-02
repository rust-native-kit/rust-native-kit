fn main() {
    println!("cargo:rerun-if-changed=src/activity.S");
    #[cfg(feature = "view")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // The weak symbol must live in its own object. Rust fat LTO can
        // otherwise merge it with a game's strong entry before ELF linking.
        cc::Build::new()
            .file("src/activity.S")
            .compile("rnkit_embedded_activity");
    }
}
