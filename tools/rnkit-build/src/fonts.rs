//! Fonts that an app or a package brings. A build reads the family and the
//! weight from each file and copies it under a name that tells both, so a
//! host finds a face by listing one folder. Code names a font by its family.
use anyhow::{Context, Result, bail, ensure};
use rnkit_asset::{FONT_FOLDER, FONT_LIMIT, font_file};
use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub(crate) struct Face {
    pub family: String,
    pub weight: u16,
    pub italic: bool,
}

/// The name of each copied file, with where it comes from and what it holds.
#[derive(Debug, Clone, Default)]
pub(crate) struct Fonts {
    files: BTreeMap<String, (PathBuf, PathBuf)>,
    faces: BTreeMap<String, Face>,
}

fn word(bytes: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(u16::from_be_bytes(
        bytes.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    let value = u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?);
    usize::try_from(value).ok()
}

/// TrueType and OpenType with one face. A collection or a web font has
/// another first word.
fn single_face(bytes: &[u8]) -> bool {
    matches!(
        bytes.get(..4),
        Some([0, 1, 0, 0] | [b'O', b'T', b'T', b'O'] | [b't', b'r', b'u', b'e'])
    )
}

fn table<'a>(bytes: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let count = word(bytes, 4)?;
    (0..count).find_map(|i| {
        let record = 12 + 16 * i;
        (bytes.get(record..record + 4)? == tag).then_some(())?;
        let start = long(bytes, record + 8)?;
        bytes.get(start..start.checked_add(long(bytes, record + 12)?)?)
    })
}

/// The family that the platforms know a font by: the typographic family if
/// the font has one, as its lighter and heavier faces carry the same there.
fn family(names: &[u8]) -> Option<String> {
    let count = word(names, 2)?;
    let strings = word(names, 4)?;
    let mut best: Option<(u8, String)> = None;
    for i in 0..count {
        let record = 6 + 12 * i;
        let (platform, language, id) = (
            word(names, record)?,
            word(names, record + 4)?,
            word(names, record + 6)?,
        );
        if !matches!(id, 1 | 16) {
            continue;
        }
        let start = strings + word(names, record + 10)?;
        let Some(raw) = names.get(start..start + word(names, record + 8)?) else {
            continue;
        };
        let text = match platform {
            // Windows and Unicode names are UTF-16.
            0 | 3 => {
                let units: Vec<u16> = raw
                    .as_chunks()
                    .0
                    .iter()
                    .map(|pair| u16::from_be_bytes(*pair))
                    .collect();
                String::from_utf16(&units).ok()
            }
            // The old Mac names of a Latin font are ASCII.
            1 if raw.is_ascii() => String::from_utf8(raw.to_vec()).ok(),
            _ => None,
        };
        let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
            continue;
        };
        // Prefer the typographic family, then English, then Windows names.
        let rank = u8::from(id == 16) * 4
            + u8::from(platform == 3 && language == 0x0409) * 2
            + u8::from(platform == 3);
        if best.as_ref().is_none_or(|(old, _)| rank > *old) {
            best = Some((rank, text.trim().to_owned()));
        }
    }
    best.map(|(_, name)| name)
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Face> {
    ensure!(
        single_face(bytes),
        "not a TrueType or OpenType font with one face (.ttf or .otf)"
    );
    let family = table(bytes, b"name")
        .and_then(family)
        .context("the font does not name its family")?;
    ensure!(
        !family.contains(['"', '\\', '\t', '\n', '#']) && family.len() <= 120,
        "unusual family name {family:?}"
    );
    let metrics = table(bytes, b"OS/2");
    let weight = metrics.and_then(|t| word(t, 4)).unwrap_or(400);
    let italic = metrics
        .and_then(|t| word(t, 62))
        .is_some_and(|flags| flags & 1 != 0);
    Ok(Face {
        family,
        weight: weight.clamp(1, 1000) as u16,
        italic,
    })
}

fn valid(_: &str, bytes: &[u8]) -> bool {
    single_face(bytes)
}

fn generated(name: &str) -> bool {
    let Some((face, extension)) = name.split_once('.') else {
        return false;
    };
    let Some((family, weight)) = face.split_once('-') else {
        return false;
    };
    family.len() == 16
        && family.bytes().all(|c| c.is_ascii_hexdigit())
        && weight.strip_suffix('i').unwrap_or(weight).len() == 4
        && weight.bytes().take(4).all(|c| c.is_ascii_digit())
        && matches!(extension, "ttf" | "otf")
}

impl Fonts {
    /// `owner` says whose Cargo.toml lists the file, for the message.
    pub(crate) fn add(&mut self, root: &Path, path: &str, owner: &str) -> Result<()> {
        let mut add = || -> Result<()> {
            let extension = match path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()) {
                Some(e) if e == "ttf" || e == "otf" => e,
                _ => bail!("use a .ttf or .otf file"),
            };
            ensure!(
                path.starts_with("assets/")
                    && path.split('/').all(|part| !matches!(part, "" | "." | "..")),
                "use a path below assets/"
            );
            let source = PathBuf::from(path);
            let mut bytes = Vec::new();
            crate::images::open(root, &source, FONT_LIMIT)?.read_to_end(&mut bytes)?;
            let face = parse(&bytes)?;
            let name = font_file(&face.family, face.weight, face.italic, &extension);
            ensure!(
                self.files
                    .insert(name.clone(), (root.to_owned(), source))
                    .is_none(),
                "another file is already the {} {} of {}",
                face.weight,
                if face.italic { "italic" } else { "upright" },
                face.family
            );
            self.faces.insert(name, face);
            Ok(())
        };
        add().with_context(|| format!("invalid font {path:?} of {owner}"))
    }

    pub(crate) fn any(&self) -> bool {
        !self.files.is_empty()
    }

    /// The copied files with the path that a bundle finds them at.
    pub(crate) fn paths(&self) -> impl Iterator<Item = String> + '_ {
        self.files
            .keys()
            .map(|name| format!("{FONT_FOLDER}/{name}"))
    }

    /// Families with their weights, for a person who reads the build.
    pub(crate) fn summary(&self) -> String {
        let mut families: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for face in self.faces.values() {
            let slant = if face.italic { " italic" } else { "" };
            families
                .entry(&face.family)
                .or_default()
                .push(format!("{}{slant}", face.weight));
        }
        families
            .into_iter()
            .map(|(family, weights)| format!("{family} ({})", weights.join(", ")))
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub(crate) fn stage(&self, base: &Path) -> Result<()> {
        crate::images::stage(base, FONT_FOLDER, &self.files, FONT_LIMIT, valid, generated)
    }

    /// What tells a browser where each face is.
    pub(crate) fn css(&self) -> String {
        self.faces
            .iter()
            .map(|(name, face)| {
                let format = if name.ends_with(".otf") {
                    "opentype"
                } else {
                    "truetype"
                };
                format!(
                    "@font-face {{ font-family: \"{}\"; src: url(\"./{FONT_FOLDER}/{name}\") format(\"{format}\"); font-weight: {}; font-style: {}; font-display: swap; }}\n",
                    face.family,
                    face.weight,
                    if face.italic { "italic" } else { "normal" },
                )
            })
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A font file with nothing but a name and a weight.
    pub(crate) fn font(family: &str, weight: u16, italic: bool) -> Vec<u8> {
        let name: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let mut names = Vec::new();
        // The format, one record and where the strings start. Then the
        // record: Windows, Unicode BMP, English, the family, length, offset.
        for value in [0u16, 1, 18, 3, 1, 0x0409, 1, name.len() as u16, 0] {
            names.extend(value.to_be_bytes());
        }
        names.extend(&name);
        let mut metrics = vec![0u8; 64];
        metrics[4..6].copy_from_slice(&weight.to_be_bytes());
        metrics[62..64].copy_from_slice(&u16::from(italic).to_be_bytes());
        let mut file = vec![0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0];
        let mut at = 12 + 16 * 2;
        let mut body: Vec<u8> = Vec::new();
        for (tag, data) in [(b"OS/2", &metrics), (b"name", &names)] {
            file.extend(tag);
            file.extend([0u8; 4]);
            file.extend((at as u32).to_be_bytes());
            file.extend((data.len() as u32).to_be_bytes());
            at += data.len();
            body.extend(data);
        }
        file.extend(body);
        file
    }

    #[test]
    fn a_font_tells_its_family_weight_and_slant() {
        let face = parse(&font("Pretendard", 700, false)).unwrap();
        assert_eq!(
            (face.family.as_str(), face.weight, face.italic),
            ("Pretendard", 700, false)
        );
        let face = parse(&font("나눔스퀘어라운드", 400, true)).unwrap();
        assert_eq!(
            (face.family.as_str(), face.italic),
            ("나눔스퀘어라운드", true)
        );
        assert!(parse(b"ttcf\0\x01\0\0").is_err());
        assert!(parse(b"wOF2").is_err());
        assert!(parse(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
        assert!(parse(&font("A\"B", 400, false)).is_err());
    }

    #[test]
    fn fonts_are_copied_under_names_that_a_host_can_search() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("assets/fonts")).unwrap();
        std::fs::write(
            root.join("assets/fonts/R.ttf"),
            font("Pretendard", 400, false),
        )
        .unwrap();
        std::fs::write(
            root.join("assets/fonts/B.otf"),
            font("Pretendard", 700, false),
        )
        .unwrap();
        std::fs::write(root.join("assets/fonts/x.woff2"), b"wOF2").unwrap();
        let mut fonts = Fonts::default();
        fonts.add(root, "assets/fonts/R.ttf", "the app").unwrap();
        fonts.add(root, "assets/fonts/B.otf", "the app").unwrap();
        assert!(fonts.add(root, "assets/fonts/R.ttf", "the app").is_err());
        assert!(fonts.add(root, "assets/fonts/x.woff2", "the app").is_err());
        assert!(fonts.add(root, "assets/../Cargo.toml", "the app").is_err());
        assert!(fonts.add(root, "fonts/R.ttf", "the app").is_err());
        assert_eq!(fonts.summary(), "Pretendard (400, 700)");
        let out = root.join("out");
        fonts.stage(&out).unwrap();
        let names: Vec<String> = fonts.paths().collect();
        assert_eq!(names.len(), 2);
        let files: Vec<&str> = names
            .iter()
            .map(|p| p.rsplit('/').next().unwrap())
            .collect();
        let bold = rnkit_asset::pick_font(files.iter().copied(), "pretendard", 600).unwrap();
        assert!(bold.ends_with("-0700.otf") && out.join(FONT_FOLDER).join(bold).is_file());
        let css = fonts.css();
        assert!(css.contains("font-family: \"Pretendard\"") && css.contains("font-weight: 700"));
        assert!(css.contains(&format!(
            "url(\"./{FONT_FOLDER}/{bold}\") format(\"opentype\")"
        )));
        // A font that the app no longer lists leaves the folder.
        let mut fewer = Fonts::default();
        fewer.add(root, "assets/fonts/R.ttf", "the app").unwrap();
        fewer.stage(&out).unwrap();
        assert_eq!(std::fs::read_dir(out.join(FONT_FOLDER)).unwrap().count(), 1);
        Fonts::default().stage(&out).unwrap();
        assert!(!out.join(FONT_FOLDER).exists());
    }
}
