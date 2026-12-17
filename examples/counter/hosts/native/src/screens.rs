//! Shared wire numbers for the Kotlin and WinUI counter launchers.
//! The array index is the stable screen number. Building a screen is lazy.
use rust_native::{Node, View};

struct Screen {
    #[cfg(test)]
    name: &'static str,
    build: fn() -> Node,
}
macro_rules! screen {
    ($name:literal, $view:expr) => {
        Screen {
            #[cfg(test)]
            name: $name,
            build: || $view.into_node(),
        }
    };
}

const SCREENS: &[Screen] = &[
    screen!("home", counter::home()),
    screen!("switches", counter::switches()),
    screen!("fields", counter::fields()),
    screen!("history", counter::history()),
    screen!("cards", counter::cards()),
    screen!("photos", counter::photos(counter::photo_urls())),
    screen!("trial", crate::photo_trial::trial_photos()),
    screen!("layers", counter::layers()),
    screen!("scroll", counter::scrolling()),
    screen!("press", counter::pressing()),
    screen!("grid", counter::calendar_grid()),
    screen!("gallery", counter::gallery()),
    screen!("levels", counter::levels()),
    screen!("notes", counter::notes()),
    screen!("shares", counter::shares()),
    screen!("dialogs", counter::dialogs()),
    screen!("ink", counter::ink()),
    screen!("orbit", counter::orbit()),
    screen!("chapters", counter::chapters()),
    screen!("tints", counter::tints()),
    screen!("adaptive", counter::adaptive()),
    screen!("regions", counter::regions()),
    screen!("motion", counter::motion()),
    screen!("dock", counter::dock()),
    screen!("reveal", counter::reveal()),
    screen!("focus", counter::focus()),
    screen!("profile", counter::profile()),
    screen!("covers", counter::covers()),
    screen!("swatches", counter::swatches()),
    screen!("spacing", counter::spacing()),
    screen!("work", counter::work()),
    screen!("reading", counter::reading()),
    screen!("lookup", counter::lookup()),
    screen!("inbox", counter::inbox()),
];

pub(super) fn build(code: i32) -> Node {
    (SCREENS.get(code as usize).unwrap_or(&SCREENS[0]).build)()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_launchers_agree_on_every_public_screen_number() {
        let kotlin = include_str!("../../android/src/main/java/dev/rnkit/CounterActivity.kt");
        let windows = include_str!("../../windows/Program.cs");
        let mut names = std::collections::HashSet::new();
        for (id, screen) in SCREENS.iter().enumerate() {
            let name = screen.name;
            assert!(names.insert(name), "Duplicate screen {name}");
            if matches!(name, "home" | "trial") {
                continue;
            }
            let entry = format!("\"{name}\" -> {id}");
            assert!(
                kotlin.lines().any(|line| line.trim() == entry),
                "Kotlin needs {entry}"
            );
            if id <= 2 {
                continue;
            } // WinUI has a combined selector for the base examples.
            let flag = if name == "press" { "pressing" } else { name };
            assert!(
                windows.contains(&format!("var {flag} = options.Contains(\"--{name}\")")),
                "WinUI needs --{name}"
            );
            assert!(
                windows
                    .lines()
                    .any(|line| line.contains(&format!("{flag} ? OpenNative({id})"))
                        || line.contains(&format!(
                            "{flag} ? (options.Contains(\"--rust\") ? OpenNative({id})"
                        ))),
                "WinUI needs {name} at {id}"
            );
        }
        assert_eq!(
            kotlin
                .lines()
                .filter(|l| l.trim_start().starts_with('"')
                    && l.contains("\" -> ")
                    && l.split(" -> ")
                        .last()
                        .unwrap()
                        .trim()
                        .parse::<usize>()
                        .is_ok())
                .count(),
            SCREENS.len() - 2
        );
        // Building without mounting must not start the window service.
        drop(build(-1));
    }
}
