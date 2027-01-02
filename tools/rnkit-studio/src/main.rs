//! Headless project verification and platform-native Studio launch.
use anyhow::Result;
use clap::Parser;
mod launch;
#[cfg(all(feature = "desktop", target_os = "macos"))]
mod macos_launch;
#[cfg(all(feature = "desktop", target_os = "macos", feature = "project-runtime"))]
use rnkit_studio::run_mac_editor;
#[cfg(all(
    feature = "desktop",
    target_os = "macos",
    not(feature = "project-runtime")
))]
mod ui;
#[cfg(all(
    feature = "desktop",
    target_os = "macos",
    not(feature = "project-runtime")
))]
use ui::run as run_mac_editor;
#[cfg(all(
    feature = "desktop",
    target_os = "macos",
    not(feature = "project-runtime")
))]
mod viewport;
#[cfg(all(feature = "desktop", windows))]
mod windows_launch;

fn main() -> Result<()> {
    #[allow(unused_mut)]
    let mut options = launch::Options::parse();
    #[cfg(all(
        feature = "project-runtime",
        feature = "desktop",
        any(target_os = "macos", windows)
    ))]
    anyhow::ensure!(!options.play, "Use rnkit game studio --with-game --play");
    #[cfg(all(
        feature = "desktop",
        target_os = "macos",
        not(feature = "project-runtime")
    ))]
    {
        // The Finder opens the app without any arguments.
        options.start |= std::env::args_os().len() == 1 && macos_launch::in_app();
    }
    #[cfg(all(
        feature = "desktop",
        target_os = "macos",
        not(feature = "project-runtime")
    ))]
    if options.start {
        return macos_launch::run(false, false, options.window_args()?, || {
            ui::run_start(launch::editor)
        });
    }
    #[cfg(all(feature = "desktop", target_os = "macos"))]
    if !options.check {
        return macos_launch::run(
            false,
            options.build_host,
            options.window_args()?,
            move || {
                if let Some(editor) = launch::prepare(options)? {
                    run_mac_editor(editor)?;
                }
                Ok(())
            },
        );
    }
    // WinUI owns the desktop application. Only that process may perform
    // --create, --recover or --import-assets when opening an editor.
    #[cfg(all(feature = "desktop", windows))]
    if !options.check {
        return windows_launch::run(options.build_host);
    }
    if !options.check {
        anyhow::bail!("Use --check or enable the desktop feature on macOS or Windows.");
    }
    launch::prepare(options)?;
    Ok(())
}
