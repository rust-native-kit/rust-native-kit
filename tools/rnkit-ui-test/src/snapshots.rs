//! Explicitly requested window captures are compared on the build host.
//! Never update the expected files. Keep evidence for the user to review.
use super::{Context, Result, Scenario, Value, ensure, fs, json};
use image::{ImageFormat::Png, ImageReader, Rgba, RgbaImage};
use std::{
    io::Cursor,
    path::{Path, PathBuf},
};

pub(super) const MAX_FILE: u64 = 48 * 1024 * 1024;
const MAX_PIXELS: u64 = 16 * 1024 * 1024;

pub(super) fn validate(plan: &Scenario, profile: Option<&str>) -> Result<()> {
    let requested = plan.snapshots().next().is_some();
    ensure!(
        requested || profile.is_none(),
        "--snapshots requires an expect_snapshot step"
    );
    ensure!(
        !requested || profile.is_some(),
        "select an explicit --snapshots PROFILE to capture test windows"
    );
    if let Some(name) = profile {
        ensure!(
            rnkit_test::ui::snapshot_name(name),
            "expected 1..=64 lowercase letters, digits, '_' or '-' for the snapshot profile"
        );
    }
    Ok(())
}

fn decode(path: &Path) -> Result<RgbaImage> {
    let meta = fs::symlink_metadata(path)?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_FILE,
        "expected a PNG file up to 48 MiB"
    );
    let bytes = fs::read(path)?;
    let (w, h) = ImageReader::with_format(Cursor::new(&bytes), Png).into_dimensions()?;
    ensure!(
        w > 0 && h > 0 && w <= 8192 && h <= 8192 && u64::from(w) * u64::from(h) <= MAX_PIXELS,
        "snapshot dimensions exceed the allowed range"
    );
    Ok(ImageReader::with_format(Cursor::new(bytes), Png)
        .decode()?
        .into_rgba8())
}

/// Count every different visible pixel, including all pixels outside the
/// intersection after a resize. Avoid allocating an unbounded union canvas.
fn compare(expected: &RgbaImage, actual: &RgbaImage) -> (u64, Option<RgbaImage>) {
    if expected == actual {
        return (0, None);
    }
    let width = actual.width().max(expected.width());
    let height = actual.height().max(expected.height());
    // At most 8192 per side, so a 2x preview always fits. Always count
    // original pixels. Preserve even a one-pixel difference in the preview.
    let stride = if u64::from(width) * u64::from(height) <= MAX_PIXELS {
        1
    } else {
        2
    };
    let mut diff = RgbaImage::new(width.div_ceil(stride), height.div_ceil(stride));
    let mut changed = 0;
    for y in 0..height {
        let end = if y >= expected.height() {
            actual.width()
        } else if y >= actual.height() {
            expected.width()
        } else {
            width
        };
        for x in 0..end {
            let old = expected.get_pixel_checked(x, y);
            let new = actual.get_pixel_checked(x, y);
            if let (Some(a), Some(b)) = (old, new)
                && (a == b || (a[3] == 0 && b[3] == 0))
            {
                if x % stride == 0 && y % stride == 0 {
                    diff.put_pixel(x / stride, y / stride, Rgba([b[0], b[1], b[2], b[3] / 4]));
                }
            } else {
                changed += 1;
                diff.put_pixel(x / stride, y / stride, Rgba([232, 19, 88, 255]));
            }
        }
    }
    (changed, (changed > 0).then_some(diff))
}

pub(super) struct Run<'a> {
    pub root: &'a Path,
    pub dir: &'a Path,
    pub target: &'a str,
    pub driver: &'a str,
    pub profile: &'a str,
    pub scenario: &'a str,
}

pub(super) struct Mismatch {
    pub code: &'static str,
    pub index: usize,
}

// All snapshot names are generated from validated ASCII identifiers.
// Keep report paths portable when CI copies them to a different OS.
fn report_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

impl Run<'_> {
    fn baseline(&self, name: &str) -> PathBuf {
        let mut path = Path::new("tests/snapshots")
            .join(self.target)
            .join(self.driver)
            .join(format!("profile-{}", self.profile));
        for part in self.scenario.split("::") {
            path.push(format!("case-{part}"));
        }
        path.join(format!("shot-{name}.png"))
    }

    pub fn check(
        &self,
        plan: &Scenario,
        completed: usize,
        report: &mut Value,
    ) -> Result<Option<Mismatch>> {
        let mut first = None;
        let mut entries = Vec::new();
        let mut folder = None;
        for (index, name) in plan.snapshots().take_while(|(i, _)| *i < completed) {
            let source = self.dir.join(format!("capture-{index}.png"));
            let actual = decode(&source)
                .with_context(|| format!("invalid capture at step {}", index + 1))?;
            let baseline = self.baseline(name);
            let expected = self.root.join(&baseline);
            let mut entry = json!({
                "number":index+1, "name":name, "baseline":report_path(&baseline),
                "width":actual.width(), "height":actual.height()
            });
            let reference = if expected.try_exists()? {
                Some(
                    decode(&expected)
                        .with_context(|| format!("invalid baseline {}", baseline.display()))?,
                )
            } else {
                None
            };
            let (code, difference) = if let Some(image) = &reference {
                let (changed, delta) = compare(image, &actual);
                entry["changedPixels"] = json!(changed);
                entry["expectedWidth"] = json!(image.width());
                entry["expectedHeight"] = json!(image.height());
                if changed == 0 {
                    entry["status"] = json!("matched");
                    entries.push(entry);
                    continue;
                }
                entry["status"] = json!("different");
                ("SNAPSHOT_MISMATCH", delta)
            } else {
                entry["status"] = json!("missing");
                ("NO_BASELINE", None)
            };
            first.get_or_insert(Mismatch { code, index });
            // Independent reports cannot overwrite one another or a baseline.
            let relative = if let Some(path) = &folder {
                path
            } else {
                let base = self.root.join("target/rnkit/test-results");
                fs::create_dir_all(&base)?;
                let path = tempfile::Builder::new()
                    .prefix("ui-")
                    .tempdir_in(base)?
                    .keep();
                folder.insert(path.strip_prefix(self.root)?.to_owned())
            };
            let mut save = |key: &str, image: &RgbaImage| -> Result<()> {
                let path = relative.join(format!("{}-{key}.png", index + 1));
                image.save_with_format(self.root.join(&path), Png)?;
                entry[key] = json!(report_path(&path));
                Ok(())
            };
            save("actual", &actual)?;
            if let Some(image) = reference {
                save("expected", &image)?;
            }
            if let Some(delta) = difference {
                save("diff", &delta)?;
                entry["diffWidth"] = json!(delta.width());
                entry["diffHeight"] = json!(delta.height());
            }
            entries.push(entry);
        }
        report["profile"] = json!(self.profile);
        report["snapshots"] = json!(entries);
        Ok(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> Scenario {
        serde_json::from_value(json!({
            "schema":1, "name":"preview", "steps":[
                {"action":"text", "value":"Ready"},
                {"action":"snapshot", "value":"title", "id":"view.title"},
                {"action":"snapshot", "value":"window"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn captures_need_consent_and_an_explicit_portable_profile() {
        let mut scenario = plan();
        scenario.validate().unwrap();
        for profile in [None, Some(""), Some("../"), Some("Air M2")] {
            assert!(validate(&scenario, profile).is_err());
        }
        validate(&scenario, Some("apple-light_2")).unwrap();
        scenario.steps.truncate(1);
        validate(&scenario, None).unwrap();
        assert!(validate(&scenario, Some("a")).is_err());
    }

    #[test]
    fn comparison_checks_alpha_and_shape_without_counting_hidden_colors() {
        let mut a = RgbaImage::new(3, 2);
        let b = RgbaImage::new(3, 2);
        assert_eq!(compare(&a, &b), (0, None));
        a.put_pixel(2, 0, Rgba([64, 32, 255, 0]));
        assert_eq!(compare(&a, &b), (0, None));
        a.put_pixel(0, 1, Rgba([0, 0, 0, 1]));
        let (count, difference) = compare(&a, &b);
        assert_eq!(count, 1);
        assert_eq!(difference.unwrap()[(0, 1)], Rgba([232, 19, 88, 255]));
        let c = RgbaImage::new(1, 4);
        assert_eq!(compare(&b, &c).0, 6);
        assert_eq!(compare(&c, &b).0, 6);
        // Two narrow images do not require a 256 MiB difference image.
        let (count, difference) = compare(&RgbaImage::new(8192, 1), &RgbaImage::new(1, 8192));
        assert_eq!(count, 16382);
        let image = difference.unwrap();
        assert_eq!(image.dimensions(), (4096, 4096));
        assert_eq!(image[(0, 0)], Rgba([232, 19, 88, 255]));
        assert_eq!(image[(1, 1)], Rgba([0; 4]));
    }

    #[test]
    fn only_completed_steps_produce_evidence_and_never_update_references() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tempfile::tempdir()?;
        let run = Run {
            root: tmp.path(),
            dir: dir.path(),
            target: "web",
            driver: "webkit",
            profile: "test",
            scenario: "home::preview",
        };
        let plan = plan();
        let path = dir.path().join("capture-1.png");
        let mut image = RgbaImage::new(2, 2);
        image.save(&path)?;
        let mut report = json!({});
        let missing = run.check(&plan, 2, &mut report)?.unwrap();
        assert_eq!((missing.code, missing.index), ("NO_BASELINE", 1));
        assert_eq!(report["snapshots"].as_array().unwrap().len(), 1);
        let reference = tmp.path().join(run.baseline("title"));
        assert!(
            reference.ends_with("web/webkit/profile-test/case-home/case-preview/shot-title.png")
        );
        assert_eq!(
            report["snapshots"][0]["baseline"],
            "tests/snapshots/web/webkit/profile-test/case-home/case-preview/shot-title.png"
        );
        let actual = report["snapshots"][0]["actual"].as_str().unwrap();
        assert!(actual.starts_with("target/rnkit/test-results/ui-") && !actual.contains('\\'));
        assert!(!reference.exists());
        let saved = tmp
            .path()
            .join(report["snapshots"][0]["actual"].as_str().unwrap());
        assert_eq!(decode(&saved)?, image);
        fs::create_dir_all(reference.parent().unwrap())?;
        fs::copy(&saved, &reference)?;
        let original = fs::read(&reference)?;
        assert!(run.check(&plan, 2, &mut report)?.is_none());
        assert_eq!(report["snapshots"][0]["status"], "matched");
        assert!(report["snapshots"][0].get("actual").is_none());
        image.put_pixel(1, 1, Rgba([0, 0, 0, 255]));
        image.save(&path)?;
        image.save(dir.path().join("capture-2.png"))?;
        let first = run.check(&plan, 3, &mut report)?.unwrap();
        assert_eq!((first.code, first.index), ("SNAPSHOT_MISMATCH", 1));
        assert_eq!(report["snapshots"][1]["status"], "missing");
        let changed = &report["snapshots"][0];
        assert_eq!(changed["changedPixels"], 1);
        for key in ["actual", "expected", "diff"] {
            let file = tmp.path().join(changed[key].as_str().unwrap());
            assert!(file.is_file());
            assert_ne!(file, saved);
        }
        assert_eq!(original, fs::read(reference)?);
        assert_eq!(original, fs::read(saved)?);
        Ok(())
    }

    #[test]
    fn reject_invalid_captures_and_excessive_dimensions() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("capture.png");
        fs::write(&path, b"non-png")?;
        assert!(decode(&path).is_err());
        RgbaImage::new(1, 8193).save(&path)?;
        assert!(decode(&path).is_err());
        assert!(decode(dir.path()).is_err());
        Ok(())
    }
}
