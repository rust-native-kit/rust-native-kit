//! Search only selected, checked-in SDK inventories. The cold path reads
//! one table at a time. A match in a comment or a parameter type alone
//! never counts as a matching public API.
pub(super) mod summary;
use super::{Results, Search, Suggestions, normalize};
use anyhow::{Context, Result, ensure};
use memchr::{memchr, memchr_iter, memmem::Finder, memrchr};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufRead, BufReader, Read, Take},
    path::Path,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Apple,
    Swift,
    Android,
    Library,
    Windows,
    Web,
    Js,
    Overload,
}
use Format::*;
type Table = (Format, &'static str);

const DELTA: &str = "platforms/apple/rnkit-swift-sdk/simulator.tsv";

impl Format {
    fn name(self) -> &'static str {
        match self {
            Apple => "apple",
            Swift => "swift",
            Android => "android",
            Library => "android-libraries",
            Windows => "winui",
            Web => "web",
            Js => "javascript",
            Overload => "web-overload",
        }
    }
    fn header(self) -> &'static str {
        match self {
            Apple => "type\tkind\tkey\trust\tfeatures\tintroduced\tdeprecated",
            Swift => {
                "module\tkind\tkey\trust\tpath\tdeclaration\tintroduced\tdeprecated\torigin\tparameters\tresult"
            }
            Android | Library => "class\tkind\tkey\trust\tsince\tdeprecated\treach\tremoved",
            Windows => "type\tkind\tkey\trust\tfeatures\tdeprecated",
            Web | Js => {
                "type\tkind\tkey\trust\tfeatures\tspec\tchrome\tfirefox\tsafari\tdeprecated"
            }
            Overload => {
                "type\tkind\tkey\tidl\targuments\tevidence\trust\timport signature\tfeatures\tcfg\tsource"
            }
        }
    }
}

fn inventories(target: &str) -> &'static [Table] {
    match target {
        "ios" => &[
            (Apple, "platforms/apple/api-ios.tsv"),
            (Swift, "platforms/apple/rnkit-swift-sdk/api-ios.tsv"),
        ],
        "macos" => &[
            (Apple, "platforms/apple/api-macos.tsv"),
            (Swift, "platforms/apple/rnkit-swift-sdk/api-macos.tsv"),
        ],
        "android" => &[
            (Android, "platforms/android/rnkit-android-sdk/api.tsv"),
            (Library, "platforms/android/rnkit-android-libraries/api.tsv"),
        ],
        "windows" => &[(Windows, "platforms/windows/rnkit-windows-sdk/api.tsv")],
        "web" => &[
            (Web, "platforms/web/api.tsv"),
            (Js, "platforms/web/api-js.tsv"),
            (Overload, "platforms/web/api.overloads.tsv"),
        ],
        _ => unreachable!("validated target"),
    }
}

const MAX_BYTES: u64 = 64 * 1024 * 1024;
const CHUNK: usize = 256 * 1024;

/// Keep the platform row for version checks. Read other rows in contiguous
/// blocks, ending at a newline so selectors, Unicode and line numbers survive.
struct Inventory {
    first: String,
    reader: BufReader<Take<File>>,
}

impl Inventory {
    fn open(root: &Path, source: &str, format: Format) -> Result<Self> {
        let path = root
            .join(source)
            .canonicalize()
            .with_context(|| format!("SDK table unavailable: {source}"))?;
        ensure!(
            path.starts_with(root),
            "SDK table outside the selected checkout"
        );
        let file = File::open(&path)?;
        let meta = file.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= MAX_BYTES,
            "unexpected SDK table: {source}"
        );
        let mut reader = BufReader::with_capacity(CHUNK, file.take(MAX_BYTES + 1));
        let mut first = String::new();
        reader.read_line(&mut first)?;
        ensure!(
            first.lines().next() == Some(format.header()),
            "unsupported SDK table version: {source}"
        );
        first.clear();
        reader.read_line(&mut first)?;
        Ok(Self { first, reader })
    }

    fn version(&self) -> Option<&str> {
        let mut fields = self.first.lines().next()?.split('\t');
        fields.next()?;
        (fields.next()? == "platform")
            .then(|| fields.next())
            .flatten()
    }

    fn rows(mut self, mut visit: impl FnMut(usize, &str) -> Result<()>) -> Result<()> {
        visit(2, &self.first)?;
        let mut line = 3;
        loop {
            let buf = self.reader.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            if let Some(last) = memrchr(b'\n', buf) {
                let block = &buf[..=last];
                visit(line, std::str::from_utf8(block)?)?;
                line += memchr_iter(b'\n', block).count();
                self.reader.consume(last + 1);
            } else {
                // The last partial record may include the first byte of a
                // multi-byte character. Join it before validating the text.
                self.first.clear();
                self.reader.read_line(&mut self.first)?;
                visit(line, &self.first)?;
                line += 1;
            }
        }
        ensure!(
            self.reader.get_ref().limit() != 0,
            "SDK table exceeded size limit"
        );
        Ok(())
    }
}

fn identity(line: &str) -> Result<&str> {
    let n = line
        .match_indices('\t')
        .nth(2)
        .context("malformed simulator record")?
        .0;
    Ok(&line[..n])
}

pub(super) fn search(
    root: &Path,
    s: Search<'_>,
    target: &str,
    query: &str,
    results: &mut Results,
    meta: &mut Vec<Value>,
) -> Result<()> {
    let base = s.query.trim().trim_start_matches("::");
    let mut needle = base;
    for prefix in [
        "rust_native::swift_sdk::",
        "rnkit_swift_sdk::",
        "rnkit_android_sdk::",
        "rnkit_android_libraries::",
        "rnkit_windows_sdk::",
        "crate::",
    ] {
        if let Some(rest) = base.strip_prefix(prefix) {
            needle = rest;
            break;
        }
    }
    let rust_query = normalize(needle);
    if rust_query.is_empty() {
        return Ok(());
    }
    let query = if base == needle {
        query
    } else {
        rust_query.as_str()
    };
    let needle = prefilter(needle);
    visit(root, s.query, s.simulator, target, &needle, meta, |entry| {
        if let Some(score) = entry.score(query) {
            results.push(score, || entry.record());
        }
    })
}

pub(super) fn suggest(
    root: &Path,
    s: Search<'_>,
    target: &str,
    hints: &mut Suggestions,
) -> Result<()> {
    let Some(prefix) = hints.prefix.clone() else {
        return Ok(());
    };
    visit(
        root,
        s.query,
        s.simulator,
        target,
        &prefix,
        &mut Vec::new(),
        |entry| {
            if entry.rust().is_empty() {
                return;
            }
            let (owner, field) = entry.parts();
            let mut names = owner.rsplit(['.', '/']);
            let short = names.next().unwrap_or_default();
            if entry.is_type() {
                hints.offer("", short, false, || entry.record());
                if let Some(parent) = names
                    .next()
                    .or_else(|| (entry.format == Swift).then_some(entry.f[0]))
                {
                    hints.offer(parent, short, false, || entry.record());
                }
            } else if !field.is_empty() {
                let method = field.split([':', '(']).next().unwrap_or(field);
                hints.offer(short, method, false, || entry.record());
            }
        },
    )
}

fn visit(
    root: &Path,
    query: &str,
    simulator: bool,
    target: &str,
    needle: &str,
    meta: &mut Vec<Value>,
    mut accept: impl FnMut(&Entry<'_>),
) -> Result<()> {
    let root = root
        .canonicalize()
        .context("SDK checkout unavailable. Select a checkout with --kit-path")?;
    let base = query.trim().trim_start_matches("::");
    let find = Finder::new(needle.as_bytes());

    for &(format, source) in inventories(target) {
        if (base.starts_with("rnkit_swift_sdk::") || base.starts_with("rust_native::swift_sdk::"))
            && format != Swift
            || base.starts_with("rnkit_android_sdk::") && format != Android
            || base.starts_with("rnkit_android_libraries::") && format != Library
            || base.starts_with("rnkit_windows_sdk::") && format != Windows
        {
            continue;
        }
        let table = Inventory::open(&root, source, format)?;
        let info =
            |path: &str| json!({"kind":format.name(),"source":path,"version":table.version()});
        meta.push(info(source));
        let mut skip = BTreeSet::new();
        if format == Swift && simulator {
            let delta = Inventory::open(&root, DELTA, Swift)?;
            ensure!(
                table.version() == delta.version(),
                "Swift simulator delta version mismatch"
            );
            meta.push(info(DELTA));
            let empty = BTreeSet::new();
            delta.rows(|number, block| {
                if number > 2 {
                    for row in block.lines() {
                        skip.insert(identity(row)?.to_owned());
                    }
                }
                scan(block, number, (format, DELTA), &find, &empty, &mut accept)
            })?;
        }
        table.rows(|number, block| {
            scan(block, number, (format, source), &find, &skip, &mut accept)
        })?;
    }
    Ok(())
}

// Choose a token that survives camel case, snake case, selector and
// namespace spelling. Lowercase a byte-for-byte copy only for the current block.
fn prefilter(query: &str) -> String {
    let mut word = String::new();
    let mut best = String::new();
    let mut prev_lower = false;
    for c in query.chars().chain([' ']) {
        if !c.is_ascii_alphanumeric() || (prev_lower && c.is_ascii_uppercase()) {
            // Common namespace prefixes occur in almost every row of a
            // binding table. Prefer a more selective token when possible.
            let broad = |s: &str| {
                matches!(
                    s,
                    "android"
                        | "androidx"
                        | "microsoft"
                        | "windows"
                        | "web"
                        | "crate"
                        | "rust"
                        | "google"
                )
            };
            if !word.is_empty()
                && (best.is_empty() || (broad(&best), word.len()) > (broad(&word), best.len()))
            {
                best.clone_from(&word);
            }
            word.clear();
        }
        if c.is_ascii_alphanumeric() {
            word.push(c.to_ascii_lowercase());
        }
        prev_lower = c.is_ascii_lowercase();
    }
    best
}

fn scan(
    text: &str,
    mut index: usize,
    (format, path): Table,
    find: &Finder<'_>,
    skip: &BTreeSet<String>,
    accept: &mut impl FnMut(&Entry<'_>),
) -> Result<()> {
    let lower = (!find.needle().is_empty()).then(|| text.to_ascii_lowercase());
    let mut matches = lower.as_ref().map(|s| find.find_iter(s.as_bytes()));
    let mut start = 0;
    let width = format.header().split('\t').count();
    while start < text.len() {
        // A non-ASCII query can lack an ASCII token. Visit one line at a
        // time instead of asking an empty finder for every byte position.
        let found = if let Some(iter) = &mut matches {
            let Some(next) = iter.find(|&i| i >= start) else {
                break;
            };
            next
        } else {
            start
        };
        let prefix = &text.as_bytes()[start..found];
        index += memchr_iter(b'\n', prefix).count();
        let head = memrchr(b'\n', prefix).map_or(start, |i| start + i + 1);
        let tail = memchr(b'\n', &text.as_bytes()[found..]).map_or(text.len(), |i| found + i);
        let line = text[head..tail].trim_end_matches('\r');
        let line_index = index;
        start = tail + 1;
        index += 1;
        if line.is_empty() {
            continue;
        }
        if !skip.is_empty() && skip.contains(identity(line)?) {
            continue;
        }
        let mut fields = [""; 11];
        let mut parts = line.split('\t');
        for col in &mut fields[..width] {
            *col = parts.next().context("truncated SDK record")?;
        }
        ensure!(
            parts.next().is_none(),
            "unexpected field in {path}:{line_index}"
        );
        if matches!(fields[1], "platform" | "browsers" | "framework")
            || fields[3] == "- absent in simulator"
        {
            continue;
        }
        let entry = Entry {
            format,
            path,
            index: line_index,
            f: &fields,
        };
        accept(&entry);
    }
    Ok(())
}

struct Entry<'a> {
    format: Format,
    path: &'static str,
    index: usize,
    f: &'a [&'a str; 11],
}
impl Entry<'_> {
    fn rust(&self) -> &str {
        let value = self.f[if self.format == Overload { 6 } else { 3 }];
        if value.starts_with('-') { "" } else { value }
    }
    fn reason(&self) -> &str {
        if self.format == Overload {
            self.f[5]
        } else {
            self.f[3].trim_start_matches("- ")
        }
    }
    fn needs_review(&self) -> bool {
        self.format == Overload
            && !self.rust().is_empty()
            && !matches!(
                self.f[5],
                "input types" | "generated" | "variadic input types"
            )
    }
    fn parts(&self) -> (&str, &str) {
        let f = self.f;
        if self.format == Swift {
            if matches!(
                f[1],
                "swift.class"
                    | "swift.struct"
                    | "swift.enum"
                    | "swift.typealias"
                    | "swift.protocol"
            ) {
                return (f[4], "");
            }
            return f[4].rsplit_once('.').unwrap_or((f[0], f[4]));
        }
        if matches!(f[1], "type" | "extend" | "implement" | "compose") {
            return (f[0], "");
        }
        let name = f[2].split('(').next().unwrap_or("");
        (
            f[0],
            if self.format == Windows {
                name.rsplit('.').next().unwrap_or("")
            } else {
                name
            },
        )
    }
    fn is_type(&self) -> bool {
        self.parts().1.is_empty()
            && matches!(
                self.f[1],
                "type"
                    | "swift.class"
                    | "swift.struct"
                    | "swift.enum"
                    | "swift.protocol"
                    | "swift.typealias"
                    | "function"
                    | "constant"
                    | "variable"
                    | "macro"
            )
    }
    fn score(&self, q: &str) -> Option<u8> {
        let (owner, key) = self.parts();
        let is_type = self.is_type();
        let owner_short = owner.rsplit(['.', '/']).next().unwrap_or("");
        let mut best = u8::MAX;
        let mut consider = |field: &str, penalty: u8| {
            // Most candidates come from a parameter or path mentioned by
            // an unrelated declaration. Skip impossible lengths cheaply.
            if field.is_ascii() && field.len() < q.len() {
                return;
            }
            let name = normalize(field);
            let score = if name == q {
                2
            } else if name.starts_with(q) {
                10
            } else if name.ends_with(q) {
                12
            } else if name.contains(q) {
                25
            } else {
                return;
            };
            best = best.min(score + penalty);
        };
        consider(owner_short, if is_type { 0 } else { 10 });
        consider(owner, if is_type { 0 } else { 10 });
        if !key.is_empty() {
            consider(key, 1);
            consider(&format!("{owner_short}.{key}"), 0);
            consider(&format!("{owner}.{key}"), 0);
        }
        if self.format == Swift {
            consider(&format!("{}.{}", self.f[0], self.f[4]), 0);
        }
        for r in self.rust().split(',').filter(|s| !s.is_empty()) {
            consider(r.strip_prefix("crate::").unwrap_or(r), 1);
            consider(r, 1);
            let short = r.rsplit("::").next().unwrap();
            consider(short, 1);
            consider(&format!("{owner_short}.{short}"), 1);
            if !key.is_empty() {
                consider(&format!("{owner}.{short}"), 1);
            }
        }
        if best == u8::MAX {
            return None;
        }
        Some(best + u8::from(self.format == Overload) + u8::from(self.rust().is_empty()))
    }

    fn record(&self) -> Value {
        let f = self.f;
        let (owner, key) = self.parts();
        let name = if self.format == Swift {
            format!("{}.{}", f[0], f[4])
        } else if key.is_empty() && f[1] == "constructor" {
            format!("{}.new", owner.replace('/', "."))
        } else if !key.is_empty() {
            format!("{}.{key}", owner.replace('/', "."))
        } else {
            owner.replace('/', ".")
        };
        let mut data = json!({
            "name":name,"kind":f[1],"owner":owner,"layer":self.format.name(),
            "source":self.path,"line":self.index,"runtime":"unverified"
        });
        if !f[2].is_empty() {
            data["key"] = json!(f[2]);
        }
        let rust = self.rust();
        if rust.is_empty() {
            data["status"] = json!("unbound");
            data["reason"] = json!(self.reason());
        } else {
            data["status"] = json!("mapped");
            data["rust"] = json!(rust);
            if let Some(path) = rust.strip_prefix("crate::") {
                let alias = match self.format {
                    Android => Some("rnkit_android_sdk"),
                    Library => Some("rnkit_android_libraries"),
                    Windows => Some("rnkit_windows_sdk"),
                    _ => None,
                };
                if let Some(alias) = alias {
                    data["paths"] = json!([format!("{alias}::{path}")]);
                }
            }
        }
        let mut add = |key: &str, value: &str| {
            if !value.is_empty() {
                data[key] = json!(value);
            }
        };
        match self.format {
            Swift => {
                add("crate", "rnkit-swift-sdk");
                add("signature", f[5]);
                add("since", f[6]);
                add("deprecated", f[7]);
                add("origin", f[8]);
                add("parameters", f[9]);
                add("result", f[10]);
                if !rust.is_empty() {
                    data["paths"] = json!(
                        rust.split(',')
                            .map(|p| format!("rnkit_swift_sdk::{p}"))
                            .collect::<Vec<_>>()
                    );
                    data["features"] = json!([f[0]]);
                }
            }
            Apple => {
                add("since", f[5]);
                add("deprecated", f[6]);
                features(&mut data, f[4]);
            }
            Android | Library => {
                let name = if self.format == Android {
                    "rnkit-android-sdk"
                } else {
                    "rnkit-android-libraries"
                };
                add("crate", name);
                add("since", f[4]);
                add("deprecated", f[5]);
                add("reach", f[6]);
                add("removed", f[7]);
                if let Some((package, _)) = owner.rsplit_once('/')
                    && !rust.is_empty()
                {
                    let mut features = vec![package.replace('/', "-")];
                    if f[1] == "extend" {
                        features.push("extend".into());
                    }
                    data["features"] = json!(features);
                }
            }
            Windows => {
                add("crate", "rnkit-windows-sdk");
                add("deprecated", f[5]);
                features(&mut data, f[4]);
            }
            Web | Js => {
                add("spec", f[5]);
                add("deprecated", f[9]);
                data["browsers"] =
                    json!({"chrome":known(f[6]),"firefox":known(f[7]),"safari":known(f[8])});
                features(&mut data, f[4]);
            }
            Overload => {
                add("idl", f[3]);
                add("arguments", f[4]);
                add("evidence", f[5]);
                add("signature", f[7]);
                add("cfg", f[9]);
                add("import", f[10]);
                if self.needs_review() {
                    data["status"] = json!("review");
                }
                features(&mut data, f[8]);
            }
        }
        data
    }
}
fn known(s: &str) -> Option<&str> {
    (!s.is_empty()).then_some(s)
}
fn features(entry: &mut Value, list: &str) {
    if list.is_empty() {
        return;
    }
    let mut features = vec![];
    for item in list.split('+') {
        if item == "web_sys_unstable_apis" {
            entry["cfg"] = json!(item);
        } else if !item.is_empty() && !features.contains(&item) {
            features.push(item);
        }
    }
    if !features.is_empty() {
        entry["features"] = json!(features);
    }
}
