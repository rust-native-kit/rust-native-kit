//! Fonts that the build put next to the program, in `rnkit-fonts`. The name
//! of each file tells its family and weight.
use std::cell::OnceCell;

thread_local! {
    static FILES: OnceCell<Vec<String>> = const { OnceCell::new() };
}

fn read() -> Vec<String> {
    let folder = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join(rnkit_asset::FONT_FOLDER)));
    let Some(Ok(items)) = folder.map(std::fs::read_dir) else {
        return Vec::new();
    };
    items
        .filter_map(|item| item.ok()?.file_name().into_string().ok())
        .collect()
}

/// What WinUI takes for a family: the file and the family for a font of the
/// app, and the bare name for one of the system.
pub(crate) fn source(family: &str, weight: u16) -> String {
    FILES.with(|files| {
        let files = files.get_or_init(read).iter().map(String::as_str);
        match rnkit_asset::pick_font(files, family, weight) {
            Some(file) => format!("ms-appx:///{}/{file}#{family}", rnkit_asset::FONT_FOLDER),
            None => family.to_owned(),
        }
    })
}
