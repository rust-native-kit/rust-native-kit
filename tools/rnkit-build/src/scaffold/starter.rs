//! Keep starters in the CLI so registry users can also work offline.
//! The examples and UI checks use the same sources as the generated apps.
use super::Sources;
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Starter {
    /// What `rnkit init` creates.
    #[default]
    App,
    /// The others drive the kit's own checks.
    Reader,
    Routing,
    Conversation,
    ListTabs,
}

impl std::str::FromStr for Starter {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "app" => Ok(Self::App),
            "reader" => Ok(Self::Reader),
            "routing" => Ok(Self::Routing),
            "conversation" => Ok(Self::Conversation),
            "list-tabs" => Ok(Self::ListTabs),
            _ => bail!("unknown example {value:?}. Leave --example out for the standard app"),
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
    /// The file to open first.
    pub fn entry(self) -> &'static str {
        match self {
            Self::App => "src/screens/home/mod.rs",
            _ => "src/app.rs",
        }
    }

    pub(super) fn files(self) -> Sources {
        match self {
            Self::App => sources!(
                "app/",
                "src/lib.rs",
                "src/app.rs",
                "src/theme.rs",
                "src/components/mod.rs",
                "src/components/page.rs",
                "src/router/mod.rs",
                "src/router/routes.rs",
                "src/router/tabs.rs",
                "src/screens/mod.rs",
                "src/screens/home/mod.rs",
                "src/screens/details/mod.rs",
                "src/screens/docs/mod.rs",
                "src/screens/docs/link.rs",
                "tests/ui.rs",
                "assets/logo.png",
                "assets/house-muted.png",
                "assets/house-on.png",
                "assets/compass-muted.png",
                "assets/compass-on.png",
                "assets/arrow-left.png",
                "LUCIDE-LICENSE.txt",
            ),
            Self::Reader => sources!(
                "",
                "src/lib.rs",
                "src/app.rs",
                "src/screens/mod.rs",
                "src/screens/reader.rs",
                "src/model.rs",
                "tests/ui.rs",
            ),
            Self::Routing => {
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
                files.extend(sources!(
                    "routing/",
                    "src/app.rs",
                    "src/router/mod.rs",
                    "src/router/routes.rs",
                    "src/screens/mod.rs",
                    "src/screens/library.rs",
                    "src/screens/saved.rs",
                    "src/screens/story.rs",
                    "tests/ui.rs"
                ));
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
            Self::Reader | Self::ListTabs => Ok(String::new()),
            Self::App | Self::Routing | Self::Conversation => {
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
        }
    }

    /// What the app shows, where to start and the name of its UI test.
    pub(super) fn guide(self, template: &str) -> String {
        let (intro, places, case) = match self {
            Self::App => (
                "Two tabs, and a details screen that Home opens.",
                "- Each screen starts in `src/screens/<name>/mod.rs`. Keep its own components beside it.\n- `src/router/tabs.rs` holds the tabs. `src/router/routes.rs` holds the addresses.\n- `src/components/` holds views used by multiple screens.\n- `src/theme.rs` holds the colors for light and dark mode.\n- As the app grows, add `#[model]` types with methods in `src/models/` and `#[api]` functions in `src/api.rs`.",
                "open_details",
            ),
            Self::Routing => (
                "Stories with addresses for the checks of the kit.",
                "- `src/screens/` has one file for each screen.\n- `src/router/routes.rs` holds the addresses.",
                "story_routes",
            ),
            Self::Conversation => (
                "A long conversation for the checks of the kit.",
                "- `src/screens/inbox.rs` is the conversation, its details and its archive.\n- `src/app.rs` names the pictures in `assets/walk`.",
                "conversation",
            ),
            Self::Reader => (
                "A page counter for the checks of the kit.",
                "- `src/screens/reader.rs` is the screen that `src/app.rs` opens.\n- `src/model.rs` holds its rules.",
                "reader_pages",
            ),
            Self::ListTabs => (
                "Lists for the checks of the kit.",
                "- `src/screens/` has one file for each tab of `src/app.rs`.",
                "reading_positions",
            ),
        };
        template
            .replace("__ENTRY__", self.entry())
            .replace("__INTRO__", intro)
            .replace("__PLACES__", places)
            .replace("__SCENARIO__", case)
    }
}
