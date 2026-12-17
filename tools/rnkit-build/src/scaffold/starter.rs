//! Keep starters in the CLI so registry users can also work offline.
//! The examples and UI checks use the same sources as the generated apps.
use super::Sources;
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Starter {
    #[default]
    Reader,
    Tabs,
    Routing,
    Conversation,
    ListTabs,
}

impl std::str::FromStr for Starter {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "reader" => Ok(Self::Reader),
            "tabs" => Ok(Self::Tabs),
            "routing" => Ok(Self::Routing),
            "conversation" => Ok(Self::Conversation),
            "list-tabs" => Ok(Self::ListTabs),
            _ => bail!(
                "unknown example {value:?}. Choose reader, tabs, routing, conversation or list-tabs"
            ),
        }
    }
}

macro_rules! sources {
    ($dir:literal, $($file:literal),+ $(,)?) => {
        vec![$((
            $file.to_string(),
            include_bytes!(concat!("../../templates/", $dir, $file)).to_vec(),
        )),+]
    };
}

impl Starter {
    pub fn entry(self) -> &'static str {
        "src/app.rs"
    }

    pub(super) fn files(self) -> Sources {
        match self {
            Self::Reader => sources!(
                "",
                "src/lib.rs",
                "src/app.rs",
                "src/screens/mod.rs",
                "src/screens/reader.rs",
                "src/model.rs",
                "tests/ui.rs",
            ),
            Self::Tabs | Self::Routing => {
                let mut files = sources!(
                    "router/",
                    "src/lib.rs",
                    "src/components/mod.rs",
                    "src/components/page.rs",
                    "src/router/tabs.rs",
                    "src/theme/mod.rs",
                    "assets/house-muted.png",
                    "assets/house-on.png",
                    "assets/bookmark-muted.png",
                    "assets/bookmark-on.png",
                    "assets/arrow-left.png",
                    "LUCIDE-LICENSE.txt",
                );
                files.extend(if self == Self::Tabs {
                    sources!(
                        "tabs/",
                        "src/app.rs",
                        "src/router/mod.rs",
                        "src/screens/mod.rs",
                        "src/screens/library.rs",
                        "src/screens/saved.rs",
                        "tests/ui.rs"
                    )
                } else {
                    sources!(
                        "routing/",
                        "src/app.rs",
                        "src/router/mod.rs",
                        "src/router/routes.rs",
                        "src/screens/mod.rs",
                        "src/screens/library.rs",
                        "src/screens/saved.rs",
                        "src/screens/story.rs",
                        "tests/ui.rs"
                    )
                });
                files
            }
            Self::Conversation => sources!(
                "conversation/",
                "src/lib.rs",
                "src/app.rs",
                "src/screens/mod.rs",
                "src/screens/inbox.rs",
                "tests/ui.rs",
                "assets/walk/0.png",
                "assets/walk/1.png",
                "assets/walk/2.png",
                "assets/walk/3.png",
                "assets/walk/4.png",
                "assets/walk/5.png",
                "assets/walk/6.png",
                "assets/walk/7.png",
                "assets/walk/8.png",
                "assets/walk/9.png",
                "assets/walk/10.png",
                "assets/walk/11.png",
                "assets/walk/12.png",
                "assets/walk/13.png",
                "assets/walk/14.png",
                "assets/walk/15.png",
            ),
            Self::ListTabs => sources!(
                "list-tabs/",
                "src/lib.rs",
                "src/app.rs",
                "src/screens/mod.rs",
                "src/screens/edits.rs",
                "src/screens/list.rs",
                "src/screens/offset.rs",
                "src/screens/scroll.rs",
                "tests/ui.rs",
                "tests/steps/edits.rs",
                "tests/steps/offset.rs",
                "tests/steps/scroll.rs",
            ),
        }
    }

    pub(super) fn manifest(self, files: &Sources) -> Result<String> {
        match self {
            Self::Reader => Ok(String::new()),
            Self::Conversation | Self::Tabs | Self::Routing => {
                let images: Vec<_> = files
                    .iter()
                    .map(|(name, _)| name)
                    .filter(|name| name.starts_with("assets/"))
                    .collect();
                let mut settings = format!("images = {}\n", serde_json::to_string(&images)?);
                if self == Self::Routing {
                    settings.push_str("\n[package.metadata.rnkit.web]\nbase_path = \"/\"\n");
                }
                Ok(settings)
            }
            Self::ListTabs => Ok("\n[package.metadata.rnkit.window]\nsize = [440, 520]\n".into()),
        }
    }

    pub(super) fn guide(self, template: &str) -> String {
        let (intro, case, edits) = match self {
            Self::Reader => (
                "Edit the screen in `src/screens/reader.rs` and keep page rules in `src/model.rs`.",
                "reader_pages",
                "Change a button title in the reader to keep your current page. Editing the callback triggers a restart.",
            ),
            Self::Tabs => (
                "Declare the tabs here. Edit labels and icons in `src/router/tabs.rs` and each independent screen in `src/screens/`.",
                "retained_tabs",
                "Advance one page, switch to Saved, and return to Library. The first tab keeps its reading position.",
            ),
            Self::Routing => (
                "The Library and Saved tabs share the shell in `src/router/tabs.rs`. Read `src/router/routes.rs` for the path allowlist and `src/screens/library.rs` for a typed push.",
                "story_routes",
                "Try Read story, then Finish reading. Switch to Saved and use the book icon to open /library/river on the Library stack. Web uses browser history. Serve the app HTML for public paths with assets rooted at /, or use BrowserAddress::Fragment and set web.base_path to your deployment directory for static hosting.",
            ),
            Self::Conversation => (
                "The conversation in `src/screens/inbox.rs` has 100,000 messages, a draft, details and an archive. The sample loads only visible rows. Its 16 illustrations are packaged with the app. To replace them, keep the paths in `src/app.rs` and the images list in Cargo.toml in sync.",
                "conversation",
                "Edit a message or open its details and return to check draft retention. Run the `send_from_keyboard` UI test to exercise Return.",
            ),
            Self::ListTabs => (
                "Each tab keeps its own reading position. The examples in `src/screens/edits.rs`, `src/screens/offset.rs` and `src/screens/scroll.rs` cover row changes, fixed rows and two scroll directions.",
                "reading_positions",
                "Switch tabs and return to the list to check its current selection. Run `list_edits`, `list_offset` or `scroll_axes` for one tab, and `swapping` for repeated tab changes.",
            ),
        };
        template
            .replace("__ENTRY__", self.entry())
            .replace("__INTRO__", intro)
            .replace("__SCENARIO__", case)
            .replace("__TRY__", edits)
    }
}
