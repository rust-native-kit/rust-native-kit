//! Bring the hosts of an app to the templates of this release. The files
//! belong to the app, so only `rnkit upgrade` writes them, and it keeps what
//! the app changed: the change of the kit is merged like a branch in Git.
use crate::{Project, scaffold};
use anyhow::{Context, Result};
use std::{fs, path::PathBuf};

macro_rules! history {
    ($($file:literal),* $(,)?) => {
        &[$(($file, include_str!(concat!("../../templates/history/", $file)))),*]
    };
}
/// Host files of earlier releases, as `release/platform/file`. A file is
/// listed under the first release that had this text.
const HISTORY: &[(&str, &str)] = include!("hosts/history.rs");

/// What an upgrade does with one host file.
#[derive(Debug)]
pub struct HostChange {
    /// Relative to the app.
    pub path: PathBuf,
    /// The merged file, or none when the app and the kit changed the same lines.
    pub merged: Option<String>,
    /// What the kit changed, as a patch. Without a merged file it goes from the
    /// file of the app to the one with the lines of the kit.
    pub patch: String,
}

/// Lines that differ, to find the template that a file started from.
fn distance(a: &str, b: &str) -> usize {
    diffy::create_patch(a, b)
        .hunks()
        .iter()
        .flat_map(|hunk| hunk.lines())
        .filter(|line| !matches!(line, diffy::Line::Context(_)))
        .count()
}

/// The lines of a file that a compiler reads.
fn code(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| {
            let comment =
                line.starts_with("//") || (line.starts_with("<!--") && line.ends_with("-->"));
            !line.is_empty() && !comment
        })
        .map(str::to_owned)
        .collect()
}

/// Close the conflicts of a merge. Where both sides have the same code and only
/// a comment differs, the app keeps its own. The rest takes the lines of the
/// kit, and false says that a person has to choose.
fn settle(conflicted: &str) -> (String, bool) {
    let (mut text, mut settled) = (String::new(), true);
    let (mut ours, mut theirs) = (Vec::new(), Vec::new());
    let mut side = 0;
    for line in conflicted.split_inclusive('\n') {
        let start = line.get(..7).unwrap_or_default();
        match (side, start) {
            (0, "<<<<<<<") => side = 1,
            (1, "|||||||") => side = 2,
            (1 | 2, "=======") => side = 3,
            (3, ">>>>>>>") => {
                let same = code(&ours) == code(&theirs);
                settled &= same;
                text.extend(if same { &ours } else { &theirs }.iter().copied());
                ours.clear();
                theirs.clear();
                side = 0;
            }
            (0, _) => text.push_str(line),
            (1, _) => ours.push(line),
            (3, _) => theirs.push(line),
            _ => {}
        }
    }
    (text, settled)
}

/// None when the file has everything of the current template.
fn upgrade(file: &str, earlier: &[String], current: &str) -> Option<(Option<String>, String)> {
    // Git on Windows can check a file out with other line ends.
    let windows = file.contains("\r\n");
    let unix = |text: &str| text.replace("\r\n", "\n");
    let ours = unix(file);
    let current = &unix(current);
    let earlier: Vec<_> = earlier.iter().map(|text| unix(text)).collect();
    let mut base = current;
    let mut best = distance(current, &ours);
    for old in earlier.iter().rev() {
        let lines = distance(old, &ours);
        if lines < best {
            (base, best) = (old, lines);
        }
    }
    if base == current {
        return None;
    }
    let (merged, patch) = match diffy::merge(base, &ours, current) {
        Ok(text) => (Some(text), diffy::create_patch(base, current).to_string()),
        Err(text) => {
            let (text, settled) = settle(&text);
            // Only what the app still lacks, and not what it has already.
            let patch = diffy::create_patch(&ours, &text).to_string();
            (settled.then_some(text), patch)
        }
    };
    if merged.as_ref() == Some(&ours) {
        return None;
    }
    let merged = merged.map(|text| {
        if windows {
            text.replace('\n', "\r\n")
        } else {
            text
        }
    });
    Some((merged, patch))
}

impl Project {
    /// Host files that lack a change of the kit. Nothing is written.
    pub fn outdated_hosts(&self) -> Result<Vec<HostChange>> {
        let name = &self.name;
        let mut changes = Vec::new();
        for &target in &self.config().targets {
            for &(file, template) in scaffold::host(target) {
                let path = self.root.join(file);
                // An app may have replaced a part of its host.
                if !path.is_file() {
                    continue;
                }
                let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
                let earlier: Vec<_> = HISTORY
                    .iter()
                    .filter(|(old, _)| {
                        old.split_once('/').map(|(_, old)| old) == file.strip_prefix("hosts/")
                    })
                    .map(|(_, old)| scaffold::render(old, name))
                    .collect();
                if let Some((merged, patch)) =
                    upgrade(&text, &earlier, &scaffold::render(template, name))
                {
                    changes.push(HostChange {
                        path: file.into(),
                        merged,
                        patch,
                    });
                }
            }
        }
        Ok(changes)
    }

    /// Write every file that merged and return all changes.
    pub fn upgrade_hosts(&self) -> Result<Vec<HostChange>> {
        let changes = self.outdated_hosts()?;
        for change in &changes {
            if let Some(text) = &change.merged {
                let path = self.root.join(&change.path);
                fs::write(&path, text).with_context(|| path.display().to_string())?;
            }
        }
        Ok(changes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const OLD: &str = "a\nb\nc\nd\ne\nf\ng\nh\n";
    const NEW: &str = "a\nb\nnew\nc\nd\ne\nf\ng\nh\n";

    fn run(file: &str) -> Option<Option<String>> {
        upgrade(file, &[OLD.into()], NEW).map(|(merged, _)| merged)
    }
    #[test]
    fn an_untouched_file_becomes_the_template() {
        assert_eq!(run(OLD), Some(Some(NEW.into())));
        assert_eq!(run(NEW), None);
    }
    #[test]
    fn changes_of_the_app_stay() {
        let ours = OLD.replace("g\n", "mine\ng\n");
        let merged = NEW.replace("g\n", "mine\ng\n");
        assert_eq!(run(&ours), Some(Some(merged.clone())));
        assert_eq!(run(&merged), None, "a second upgrade has nothing to do");
        assert_eq!(
            run(&ours.replace('\n', "\r\n")),
            Some(Some(merged.replace('\n', "\r\n")))
        );
    }
    #[test]
    fn the_same_lines_are_left_to_a_person() {
        assert_eq!(run(&OLD.replace("b\nc\n", "b\nmine\nc\n")), Some(None));
    }
    #[test]
    fn a_comment_of_the_app_is_no_conflict() {
        // The app took the change by hand and wrote its own comment.
        let old = "a\nb\nc\nd\ne\nf\ng\nh\n";
        let new = "a\nb\n// why\nnew\nc\nd\ne\nf\ng\nmore\nh\n";
        let mine = "a\nb\n// 이유\nnew\nc\nd\ne\nf\ng\nh\n";
        let (merged, _) = upgrade(mine, &[old.into()], new).unwrap();
        assert_eq!(merged.unwrap(), mine.replace("g\n", "g\nmore\n"));
    }
    #[test]
    fn a_conflict_shows_only_what_is_missing() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\n";
        let new = "a\nkit 1\nkit 2\nkit 3\nc\nd\ne\nf\ng\nh\ni\nj\nadded\nk\nl\n";
        let mine = "a\nmine\nc\nd\ne\nf\ng\nh\ni\nj\nadded\nk\nl\n";
        let (merged, patch) = upgrade(mine, &[old.into()], new).unwrap();
        assert!(merged.is_none());
        assert!(patch.contains("-mine\n+kit 1\n+kit 2\n+kit 3\n"), "{patch}");
        assert!(!patch.contains("added"), "{patch}");
    }
    #[test]
    fn every_earlier_host_arrives_at_the_current_one() {
        assert!(!HISTORY.is_empty());
        for (file, old) in HISTORY {
            let (_, path) = file.split_once('/').unwrap();
            let current = crate::Target::ALL
                .iter()
                .flat_map(|target| scaffold::host(*target))
                .find(|(name, _)| name.strip_prefix("hosts/") == Some(path));
            let Some((_, current)) = current else {
                continue;
            };
            let render = |text| scaffold::render(text, "notes");
            let (merged, _) = upgrade(&render(old), &[render(old)], &render(current)).unwrap();
            let text = |text: &str| text.replace("\r\n", "\n");
            assert_eq!(
                merged.as_deref().map(text),
                Some(text(&render(current))),
                "{file}"
            );
        }
    }
    #[test]
    fn the_folder_and_the_list_agree() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/history");
        for (file, _) in HISTORY {
            assert!(folder.join(file).is_file());
        }
    }
}
