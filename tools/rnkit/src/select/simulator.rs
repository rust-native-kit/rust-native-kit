use anyhow::Result;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue,
    style::Stylize,
    terminal,
};
use rnkit_dev::Destination;
use std::io::Write;

// Always return an index into the original discovery snapshot. Destination
// names can repeat across runtimes, even within the same search result.
fn matches(choices: &[Destination], filter: &str) -> Vec<usize> {
    let query = filter.trim().to_lowercase();
    choices
        .iter()
        .enumerate()
        .filter_map(|(index, s)| {
            let label = format!(
                "{} {} {} {}",
                s.device.name,
                s.kind.os(),
                s.version,
                s.kind.label()
            )
            .to_lowercase();
            let name = query.split_whitespace().all(|word| label.contains(word));
            let udid = query.len() >= 4 && s.device.id.to_ascii_lowercase().starts_with(&query);
            (name || udid).then_some(index)
        })
        .collect()
}

fn visible(index: usize, count: usize, height: usize) -> std::ops::Range<usize> {
    let rows = height.saturating_sub(3).max(1);
    let start = index
        .saturating_sub(rows / 2)
        .min(count.saturating_sub(rows));
    start..(start + rows).min(count)
}

// Device names are editable. Never pass their control sequences through
// to the terminal or allow a long name to scroll the selected row off screen.
fn clipped(text: &str, mut columns: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take_while(|c| {
            let width = if c.is_ascii() { 1 } else { 2 };
            if columns < width {
                return false;
            }
            columns -= width;
            true
        })
        .collect()
}

pub(super) fn prompt(choices: &[Destination]) -> Result<usize> {
    let mut out = std::io::stderr();
    let _terminal = super::Terminal::enter(&mut out)?;
    let color = std::env::var_os("NO_COLOR").is_none();
    let mut filter = String::new();
    let mut index = 0usize;
    loop {
        let hits = matches(choices, &filter);
        let count = hits.len();
        let (width, height) = terminal::size().unwrap_or((80, 24));
        let columns = if width < 2 {
            79
        } else {
            usize::from(width) - 1
        };
        let height = if height == 0 { 24 } else { usize::from(height) };
        let rows = visible(index, count, height);
        let mut frame = Vec::new();
        queue!(
            frame,
            cursor::MoveTo(0, 0),
            terminal::Clear(terminal::ClearType::All)
        )?;
        if height >= 3 {
            let pos = if count == 0 { 0 } else { index + 1 };
            let header = format!("RNKit  Devices  {pos}/{count}");
            write!(frame, "{}\r\n", clipped(&header, columns))?;
        }
        if height >= 4 {
            let hint = if filter.is_empty() {
                "Type to filter   Up/Down to move   Enter to select   Esc to cancel".into()
            } else {
                format!("Filter: {filter}")
            };
            write!(frame, "{}\r\n", clipped(&hint, columns))?;
        }
        for i in rows.clone() {
            let s = &choices[hits[i]];
            let marker = if i == index { ">" } else { " " };
            let state = s.status();
            let row = if columns >= 50 {
                format!(
                    "{marker} {:<10} {:<24} {} {:<6}  {state}",
                    s.kind.label(),
                    s.device.name,
                    s.kind.os(),
                    s.version
                )
            } else {
                format!("{marker} {}  {}  {state}", s.device.name, s.version)
            };
            let line = clipped(&row, columns);
            if i == index && color {
                write!(frame, "{}", line.cyan().bold())?;
            } else {
                write!(frame, "{line}")?;
            }
            if height >= 2 {
                write!(frame, "\r\n")?;
            }
        }
        if let Some(&chosen) = hits.get(index) {
            if height >= 2 {
                let s = &choices[chosen];
                let footer = if columns >= 50 {
                    format!("ID  {}", s.device.id)
                } else {
                    let state = s.status();
                    format!("{} {}  {state}  {}", s.kind.os(), s.version, s.device.id)
                };
                write!(frame, "{}", clipped(&footer, columns))?;
            }
        } else {
            write!(
                frame,
                "{}",
                clipped("No match. Backspace to edit the filter.", columns)
            )?;
        }
        out.write_all(&frame)?;
        out.flush()?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let last = count.saturating_sub(1);
        match key.code {
            KeyCode::Esc => anyhow::bail!(super::Cancelled),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                anyhow::bail!(super::Cancelled)
            }
            KeyCode::Up => index = index.checked_sub(1).unwrap_or(last),
            KeyCode::Down => index = if index >= last { 0 } else { index + 1 },
            KeyCode::Home => index = 0,
            KeyCode::End => index = last,
            KeyCode::PageUp => index = index.saturating_sub(rows.len()),
            KeyCode::PageDown => index = (index + rows.len()).min(last),
            KeyCode::Enter if count != 0 => return Ok(hits[index]),
            KeyCode::Backspace => {
                filter.pop();
                index = 0;
            }
            KeyCode::Char(c)
                if !c.is_control()
                    && !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                filter.push(c);
                index = 0;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_matches_model_and_runtime_without_using_random_digits_from_ids() {
        let sim = |name: &str, version: &str, id: &str| Destination {
            kind: rnkit_dev::DeviceKind::Simulator,
            device: rnkit_dev::Device {
                id: id.into(),
                name: name.into(),
            },
            version: version.into(),
            booted: false,
            hidden: false,
        };
        let devices = [
            sim("iPad Pro 13-inch", "26.2", "11ABCDE0"),
            sim("iPad Pro 11-inch", "27.2", "ABCD1234"),
            sim("iPad Pro 11-inch", "26.2", "DEADBEEF"),
        ];
        assert_eq!(matches(&devices, "IPAD 11"), [1, 2]);
        assert_eq!(matches(&devices, "11 26.2"), [2]);
        assert_eq!(matches(&devices, "abcd"), [1]);
        assert!(matches(&devices, "iPhone").is_empty());
    }

    #[test]
    fn small_terminals_keep_the_selection_visible() {
        for height in 1..32 {
            for index in 0..23 {
                let range = visible(index, 23, height);
                assert!(range.contains(&index));
                assert!(range.end <= 23);
                assert!(range.len() <= height.saturating_sub(3).max(1));
            }
        }
        assert!(visible(0, 0, 20).is_empty());
        assert_eq!(clipped("한글\n\r\x1b[\tA", 5), "한글[");
    }
}
