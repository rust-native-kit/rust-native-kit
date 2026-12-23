//! The two editors of WinUI. A password has a control of its own, which never
//! tells where its caret is.
use rnkit_platform::{Edit, selection_after};
use rnkit_windows_sdk::Microsoft::UI::Xaml::{
    Controls::{Control, PasswordBox, PasswordRevealMode, TextBox},
    FocusState,
};
use windows_core::{HSTRING, Interface, Result};

#[derive(Clone)]
pub(super) enum Words {
    Open(TextBox),
    Secret(PasswordBox),
}
impl Words {
    pub fn secret(hint: &str) -> Result<Self> {
        let view = PasswordBox::new()?;
        view.SetPlaceholderText(&HSTRING::from(hint))?;
        view.SetPasswordRevealMode(PasswordRevealMode::Hidden)?;
        Ok(Self::Secret(view))
    }
    pub fn control(&self) -> Result<Control> {
        match self {
            Self::Open(view) => view.cast(),
            Self::Secret(view) => view.cast(),
        }
    }
    pub fn text(&self) -> Result<String> {
        let text = match self {
            Self::Open(view) => view.Text(),
            Self::Secret(view) => view.Password(),
        }?;
        let text = text.to_string_lossy();
        Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
    }
    pub fn write(&self, value: &HSTRING) -> Result<()> {
        match self {
            Self::Open(view) => {
                let old = view.Text()?;
                if old != *value {
                    let start = view.SelectionStart()?.max(0) as usize;
                    let end = start + view.SelectionLength()?.max(0) as usize;
                    let (a, b) = selection_after(
                        &old.to_string_lossy(),
                        &value.to_string_lossy(),
                        start,
                        end,
                    );
                    view.SetText(value)?;
                    view.Select(a as i32, (b - a) as i32)?;
                }
            }
            Self::Secret(view) => {
                if view.Password()? != *value {
                    view.SetPassword(value)?;
                }
            }
        }
        Ok(())
    }
    pub fn select_all(&self) -> Result<()> {
        match self {
            Self::Open(view) => view.SelectAll(),
            Self::Secret(view) => view.SelectAll(),
        }
    }
    pub fn select(&self, from: u32, to: u32) -> Result<()> {
        let Self::Open(view) = self else {
            return Ok(());
        };
        let long = view.Text()?.len() as i32;
        let [from, to] = [from, to].map(|at| i32::try_from(at).unwrap_or(long).min(long));
        view.Select(from, to - from)
    }
    pub fn selected(&self) -> Result<Edit> {
        let Self::Open(view) = self else {
            return Ok(Edit::Selected(None));
        };
        let from = view.SelectionStart()?.max(0) as u32;
        let to = from + view.SelectionLength()?.max(0) as u32;
        let known = to > 0 || view.FocusState()? != FocusState::Unfocused;
        Ok(Edit::Selected(known.then_some((from, to))))
    }
}
