use anyhow::{Result, ensure};
use rnkit_build::Target;
use std::io::{self, IsTerminal};

#[derive(Debug)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

fn interactive() -> bool {
    io::stdin().is_terminal() && io::stderr().is_terminal() && std::env::var_os("CI").is_none()
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
mod simulator;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_picker() -> Option<rnkit_dev::DevicePicker> {
    interactive().then_some(simulator::prompt)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub fn device_picker() -> Option<rnkit_dev::DevicePicker> {
    None
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
struct Terminal;

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Terminal {
    fn enter(output: &mut io::Stderr) -> Result<Self> {
        use crossterm::{cursor, execute, terminal};
        terminal::enable_raw_mode()?;
        let restore = Self;
        execute!(output, terminal::EnterAlternateScreen, cursor::Hide)?;
        Ok(restore)
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Drop for Terminal {
    fn drop(&mut self) {
        use crossterm::{cursor, execute, terminal};
        let _ = execute!(io::stderr(), cursor::Show, terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub fn select(choices: &[Target], multi: bool, ai: bool) -> Result<(Vec<Target>, bool)> {
    if !multi && choices.len() == 1 {
        return Ok((choices.to_vec(), false));
    }
    let option = if multi { "--targets" } else { "--target" };
    ensure!(
        interactive(),
        "specify {option} in non-interactive mode (choices: {})",
        choices
            .iter()
            .map(|t| t.name())
            .collect::<Vec<_>>()
            .join(", ")
    );
    prompt(choices, multi, ai)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn prompt(_: &[Target], _: bool, _: bool) -> Result<(Vec<Target>, bool)> {
    anyhow::bail!("specify the target on the command line")
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn prompt(choices: &[Target], multi: bool, ai: bool) -> Result<(Vec<Target>, bool)> {
    let mut items = choices
        .iter()
        .map(|t| match t {
            Target::Ios => "iOS + iPadOS (macOS, Xcode)",
            Target::Android => "Android (SDK, NDK, Gradle)",
            Target::Macos => "macOS (macOS, Xcode)",
            Target::Windows => "Windows (Windows, .NET, MSVC)",
            Target::Web => "Web (wasm-pack)",
        })
        .collect::<Vec<_>>();
    if multi && !ai {
        items.push("Include AGENTS.md");
    }
    pick(choices, &items, multi, ai)
}

pub fn starter() -> Result<rnkit_build::Starter> {
    if !interactive() {
        return Ok(rnkit_build::Starter::default());
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    {
        use rnkit_build::Starter::*;
        let choices = [
            (Reader, "Reader         Single screen and local state"),
            (Tabs, "Tabs           Two tabs with independent screens"),
            (
                Routing,
                "Routing        Tab stacks, push, back and path resolution",
            ),
            (
                Conversation,
                "Conversation   Long lists, drafts and offline images",
            ),
            (
                ListTabs,
                "List tabs      Virtual lists and scroll positions",
            ),
        ];
        let labels = choices.map(|(_, label)| label);
        let (picked, _) = pick(&choices, &labels, false, false)?;
        Ok(picked[0].0)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    Ok(rnkit_build::Starter::default())
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn pick<T: Copy>(choices: &[T], items: &[&str], multi: bool, ai: bool) -> Result<(Vec<T>, bool)> {
    use crossterm::{
        cursor,
        event::{self, Event, KeyCode, KeyModifiers},
        execute, terminal,
    };
    use std::io::Write;
    let mut output = io::stderr();
    let _terminal = Terminal::enter(&mut output)?;
    let mut selected = vec![false; items.len()];
    let mut index = 0;
    loop {
        execute!(
            output,
            cursor::MoveTo(0, 0),
            terminal::Clear(terminal::ClearType::All)
        )?;
        write!(
            output,
            "RNKit  Up/Down  {}Enter to confirm  Esc to cancel\r\n",
            if multi { "Space to toggle  " } else { "" }
        )?;
        for (i, item) in items.iter().enumerate() {
            let marker = if i == index { ">" } else { " " };
            let check = if !multi {
                ""
            } else if selected[i] {
                "[x] "
            } else {
                "[ ] "
            };
            write!(output, "{marker} {check}{item}\r\n")?;
        }
        if multi && !selected[..choices.len()].contains(&true) {
            write!(output, "Select at least one platform.\r\n")?;
        }
        output.flush()?;
        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Release {
                continue;
            }
            match key.code {
                KeyCode::Up => index = (index + items.len() - 1) % items.len(),
                KeyCode::Down => index = (index + 1) % items.len(),
                KeyCode::Char(' ') if multi => selected[index] = !selected[index],
                KeyCode::Esc => anyhow::bail!(Cancelled),
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    anyhow::bail!(Cancelled)
                }
                KeyCode::Enter if !multi => return Ok((vec![choices[index]], false)),
                KeyCode::Enter if selected[..choices.len()].contains(&true) => {
                    return Ok((
                        choices
                            .iter()
                            .enumerate()
                            .filter_map(|(i, t)| selected[i].then_some(*t))
                            .collect(),
                        ai || selected.get(choices.len()) == Some(&true),
                    ));
                }
                _ => {}
            }
        }
    }
}
