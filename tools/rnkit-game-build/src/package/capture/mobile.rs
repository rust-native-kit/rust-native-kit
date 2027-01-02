mod simulator;
use super::*;
use serde_json::Value;
use std::io::{Read, Seek, Write};

#[derive(Debug)]
pub(super) enum Device {
    Mac,
    Windows,
    Sim(String),
    Ios(String),
    Android {
        adb: PathBuf,
        id: String,
        info: Value,
    },
}

const SHORT: Duration = Duration::from_secs(15);
const INSTALL: Duration = Duration::from_secs(180);

fn read_cmd(cmd: &mut Command, limit: u64) -> Result<Vec<u8>> {
    let mut tmp = tempfile::tempfile()?;
    cmd.stdout(tmp.try_clone()?);
    wait_for_exit(cmd, SHORT)?;
    ensure!(
        tmp.metadata()?.len() <= limit,
        "device response exceeds size limit"
    );
    tmp.rewind()?;
    let mut buf = vec![];
    tmp.take(limit).read_to_end(&mut buf)?;
    Ok(buf)
}
fn text(cmd: &mut Command) -> Result<String> {
    Ok(String::from_utf8(read_cmd(cmd, 256 * 1024)?)?
        .trim()
        .to_owned())
}
fn sim() -> Command {
    let mut c = Command::new("xcrun");
    c.arg("simctl");
    c
}
fn ios() -> Command {
    let mut c = Command::new("xcrun");
    c.args(["devicectl", "device"]);
    c
}
fn bridge(adb: &Path, id: &str) -> Command {
    let mut cmd = Command::new(adb);
    cmd.args(["-s", id]);
    cmd
}
fn classify(id: &str, devices: &str, props: &[String; 6]) -> &'static str {
    let [qemu, boot_qemu, hardware, model, characteristics, _] = props;
    let virtual_device = qemu == "1"
        || boot_qemu == "1"
        || id.starts_with("emulator-")
        || matches!(
            hardware.as_str(),
            "goldfish" | "ranchu" | "cuttlefish" | "vbox86"
        )
        || characteristics.split(',').any(|c| c == "emulator")
        || model.to_ascii_lowercase().contains("sdk_gphone");
    if virtual_device {
        return "android_emulator";
    }
    let usb = devices.lines().any(|s| {
        let mut fields = s.split_whitespace();
        fields.next() == Some(id)
            && fields.next() == Some("device")
            && fields.any(|v| v.starts_with("usb:") && v.len() > 4)
    });
    if usb && !hardware.is_empty() && !model.is_empty() {
        "android_usb"
    } else {
        "android_unclassified"
    }
}
impl Device {
    pub(super) fn select(
        target: Target,
        device: Option<&str>,
        require_device: bool,
    ) -> Result<Self> {
        Ok(match target{
            Target::Macos=>Self::Mac,
            Target::Windows=>Self::Windows,
            Target::Ios=>Self::Ios(device.context("an iOS device capture needs --device ID and a development signing profile for the QA bundle")?.into()),
            Target::IosSim=>{
                let list:Value=serde_json::from_slice(&read_cmd(sim().args(["list","devices","booted","--json"]),2<<20)?)?;
                let mut booted=list["devices"].as_object().context("invalid simulator list")?.values()
                    .flat_map(|v|v.as_array().into_iter().flatten())
                    .filter(|v|v["state"]=="Booted")
                    .filter_map(|v|v["udid"].as_str())
                    .filter(|id|device.is_none_or(|v|v=="booted"||v.eq_ignore_ascii_case(id)));
                let id=booted.next().context("no matching booted iOS simulator")?;
                ensure!(booted.next().is_none(),"select a booted simulator with --device UDID");
                Self::Sim(id.into())
            }
            Target::Android=>{
                let adb=android::sdk()?.join(if cfg!(windows){"platform-tools/adb.exe"}else{"platform-tools/adb"});
                let id=if let Some(serial)=device{serial.to_string()}else{
                    text(Command::new(&adb).arg("get-serialno")).context("select one Android device with --device SERIAL")?
                };
                ensure!(!id.is_empty()&&id!="unknown"&&text(bridge(&adb,&id).arg("get-state"))?=="device","Android device unavailable");
                let list=text(Command::new(&adb).args(["devices","-l"]))?;
                let prop=|name:&str|text(bridge(&adb,&id).args(["shell","getprop",name]));
                let props=[prop("ro.kernel.qemu")?,prop("ro.boot.qemu")?,prop("ro.hardware")?,prop("ro.product.model")?,prop("ro.build.characteristics")?,prop("ro.build.version.sdk")?];
                let kind=classify(&id,&list,&props);
                ensure!(!require_device||kind=="android_usb","--require-device refused {kind}. Use a USB development phone with explicit hardware details");
                // No serials, account names, process lists or other apps are stored.
                let info=json!({"kind":kind,"hardware":props[2],"model":props[3],"api_level":props[5]});
                Self::Android{adb,id,info}
            }
        })
    }
    pub(super) fn platform(&self) -> &'static str {
        match self {
            Self::Mac => "macos",
            Self::Windows => "windows",
            Self::Android { .. } => "android",
            _ => "ios",
        }
    }
    pub(super) fn info(&self) -> Value {
        let kind = match self {
            Self::Mac | Self::Windows => "desktop",
            Self::Sim(_) => "ios_simulator",
            Self::Ios(_) => "ios_device",
            Self::Android { info, .. } => return info.clone(),
        };
        json!({"kind":kind})
    }
    pub(super) fn install(&self, cfg: &Config, path: &Path) -> Result<()> {
        ensure!(
            cfg.bundle_id.ends_with(".qa"),
            "expected an isolated QA bundle"
        );
        match self {
            Self::Android { adb, id, .. } => wait_for_exit(
                bridge(adb, id)
                    .args(["install", "--no-incremental", "-r"])
                    .arg(path),
                INSTALL,
            ),
            Self::Sim(id) => wait_for_exit(sim().args(["install", id]).arg(path), INSTALL),
            Self::Ios(id) => {
                ensure!(
                    path.join("embedded.mobileprovision").is_file(),
                    "sign the QA app with a development profile before measuring on device"
                );
                wait_for_exit(
                    ios().args(["install", "app", "--device", id]).arg(path),
                    INSTALL,
                )
            }
            _ => Ok(()),
        }
    }
    pub(super) fn capture(
        &self,
        cfg: &Config,
        path: &Path,
        request: &CaptureRequest,
        checks: Checks<'_>,
        dest: &Path,
        limit: Duration,
    ) -> Result<Option<surface::LayerSample>> {
        let app = &cfg.bundle_id;
        ensure!(
            app.ends_with(".qa"),
            "refusing to replace a normal app's capture settings"
        );
        let verify_motion = checks.motion;
        let settings = request.encode_with_input(verify_motion, checks.input)?;
        let start = Instant::now();
        let mut layer = None;
        match self {
            Self::Mac | Self::Windows => {
                let exe = if matches!(self, Self::Mac) {
                    path.join("Contents/MacOS").join(cfg.bin())
                } else {
                    path.to_owned()
                };
                wait_for_exit(
                    Command::new(exe)
                        .args(["--profile"])
                        .arg(dest)
                        .env("RNKIT_CAPTURE_REQUEST", settings),
                    limit,
                )
            }
            Self::Sim(id) => {
                let home = text(sim().args(["get_app_container", id, app, "data"]))?;
                let file = Path::new(&home).join("Documents/rnkit-trace.json");
                let mut run = simulator::Simulator::launch(id, app, &settings)?;
                collect(
                    request,
                    dest,
                    start,
                    limit,
                    Duration::from_millis(300),
                    || run.read(&file, request),
                )
            }
            Self::Android { adb, id, .. } => {
                // Only run-as can write in the verification app's private files.
                let command = || bridge(adb, id);
                wait_for_exit(command().args(["shell", "am", "force-stop", app]), SHORT)?;
                let mut input = tempfile::tempfile()?;
                input.write_all(settings.as_bytes())?;
                input.rewind()?;
                wait_for_exit(
                    command()
                        .args([
                            "shell",
                            "-T",
                            "run-as",
                            app,
                            "sh",
                            "-c",
                            "'mkdir -p files && cat > files/rnkit-capture.json'",
                        ])
                        .stdin(input),
                    SHORT,
                )?;
                wait_for_exit(
                    command().args([
                        "shell",
                        "am",
                        "start",
                        "-W",
                        "-n",
                        &format!("{app}/android.app.NativeActivity"),
                    ]),
                    SHORT,
                )?;
                let _stop = Stop::new(command(), &["shell", "am", "force-stop", app]);
                let trace = "files/rnkit-trace.json";
                let read = || {
                    let head = read_cmd(
                        command()
                            .args(["exec-out", "run-as", app, "head", "-c", "512", trace])
                            .stderr(Stdio::null()),
                        2048,
                    )?;
                    if !matches_request(&head, request) {
                        return Ok(None);
                    }
                    Ok(Some(read_cmd(
                        command().args(["exec-out", "run-as", app, "cat", trace]),
                        96 << 20,
                    )?))
                };
                collect(request, dest, start, limit, Duration::from_secs(1), read)?;
                // Motion checks render extra readback frames after the trace.
                // Do not include them in a rolling compositor sample.
                if request.render_timing && !verify_motion {
                    // Read only after the requested trace has been saved,
                    // while the app is still alive. Missing dumpsys support
                    // must not discard a valid trace or relax any budget.
                    layer = surface::observe(app, |args| {
                        text(
                            command()
                                .args(["shell", "dumpsys", "SurfaceFlinger"])
                                .args(args)
                                .stderr(Stdio::null()),
                        )
                        .ok()
                    });
                }
                Ok(())
            }
            Self::Ios(id) => {
                let staging = tempfile::tempdir()?;
                let launch = staging.path().join("launch.json");
                let vars = json!({"RNKIT_CAPTURE_REQUEST":settings}).to_string();
                wait_for_exit(
                    ios()
                        .args([
                            "process",
                            "launch",
                            "--device",
                            id,
                            "--terminate-existing",
                            "--environment-variables",
                            &vars,
                            "--json-output",
                        ])
                        .arg(&launch)
                        .arg(app),
                    SHORT,
                )?;
                let result: Value = serde_json::from_reader(fs::File::open(launch)?)?;
                let pid = result["result"]["process"]["processIdentifier"]
                    .as_u64()
                    .filter(|p| *p > 0)
                    .context("could not confirm launched QA process ID")?
                    .to_string();
                let _stop = Stop::new(
                    ios(),
                    &["process", "terminate", "--device", id, "--pid", &pid],
                );
                let read = || {
                    let tmp = tempfile::tempdir_in(staging.path())?;
                    let file = tmp.path().join("rnkit-trace.json");
                    let mut cmd = ios();
                    cmd.args([
                        "copy",
                        "from",
                        "--device",
                        id,
                        "--domain-type",
                        "appDataContainer",
                        "--domain-identifier",
                        app,
                        "--source",
                        "Documents/rnkit-trace.json",
                        "--destination",
                    ])
                    .arg(&file)
                    .args(["--timeout", "10"])
                    .stderr(Stdio::null())
                    .stdout(Stdio::null());
                    if wait_for_exit(&mut cmd, SHORT).is_err() {
                        return Ok(None);
                    }
                    read_local(&file, request)
                };
                collect(request, dest, start, limit, Duration::from_secs(3), read)
            }
        }?;
        Ok(layer)
    }
}
struct Stop(Command);
impl Stop {
    fn new(mut c: Command, args: &[&str]) -> Self {
        c.args(args);
        Self(c)
    }
}
impl Drop for Stop {
    fn drop(&mut self) {
        if let Err(e) = wait_for_exit(self.0.stdout(Stdio::null()), SHORT) {
            eprintln!("Could not stop the QA app ({e})");
        }
    }
}
fn matches_request(head: &[u8], request: &CaptureRequest) -> bool {
    let prefix = format!("\"capture_id\":\"{}\"", request.id);
    head.windows(prefix.len())
        .any(|bytes| bytes == prefix.as_bytes())
}
fn read_local(path: &Path, request: &CaptureRequest) -> Result<Option<Vec<u8>>> {
    let mut f = match fs::File::open(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    let mut head = [0u8; 512];
    let n = f.read(&mut head)?;
    if !matches_request(&head[..n], request) {
        return Ok(None);
    }
    Ok(Some(rnkit_game_save::read_bounded(path, 96 << 20)?))
}
fn collect(
    request: &CaptureRequest,
    dest: &Path,
    start: Instant,
    limit: Duration,
    interval: Duration,
    mut read: impl FnMut() -> Result<Option<Vec<u8>>>,
) -> Result<()> {
    while start.elapsed() < limit {
        thread::sleep(interval);
        if let Some(data) = read()? {
            if !matches_request(&data[..data.len().min(512)], request) {
                continue;
            }
            atomic_write(dest, &data)?;
            return Ok(());
        }
    }
    bail!(
        "no matching trace after {limit:?}. Ensure the QA app attaches Capture::mobile and uses the same SDK"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn android_transport_uses_private_files_and_an_isolated_app() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir()?;
        let here = folder.path();
        let adb = here.join("test adb");
        // Exercise Command arguments, stdin, atomic collection and teardown
        // without contacting a phone or changing the machine's SDK settings.
        fs::write(
            &adb,
            r#"#!/bin/sh
set -eu
cd "$(dirname "$0")"
[ "$1" = -s ] && [ "$2" = test-usb ] || exit 50
shift 2
case "$*" in
 "shell am force-stop dev.test.game.qa") echo stopped >> events ;;
 "shell -T run-as dev.test.game.qa sh -c 'mkdir -p files && cat > files/rnkit-capture.json'") cat > request.json ;;
 "shell am start -W -n dev.test.game.qa/android.app.NativeActivity") test -s request.json; echo launched >> events ;;
 "exec-out run-as dev.test.game.qa head -c 512 files/rnkit-trace.json") head -c 512 sample.json ;;
 "exec-out run-as dev.test.game.qa cat files/rnkit-trace.json") cat sample.json ;;
 "shell dumpsys SurfaceFlinger --list | grep -F dev.test.game.qa/android.app.NativeActivity") echo 'RequestedLayerState{dev.test.game.qa/android.app.NativeActivity#19 parentId=15}' ;;
 "shell dumpsys SurfaceFlinger --latency dev.test.game.qa/android.app.NativeActivity#19") echo sampled >> events; printf '16666666\n1 40000000 9\n2 60000000 10\n' ;;
 *) exit 51 ;;
esac
"#,
        )?;
        fs::set_permissions(&adb, fs::Permissions::from_mode(0o700))?;
        let device = Device::Android {
            adb,
            id: "test-usb".to_owned(),
            info: json!({}),
        };
        let mut cfg: Config = serde_json::from_value(
            json!({"package":"game","title":"game","version":1,"bundle_id":"dev.test.game"}),
        )?;
        let req = CaptureRequest {
            id: "fresh-run".into(),
            frames: 4,
            warmup: 1,
            render_timing: false,
            gpu_passes: false,
            target_hz: Some(60),
        };
        let dest = here.join("result.json");
        let capture = |config: &Config| {
            device.capture(
                config,
                here,
                &req,
                Checks::default(),
                &dest,
                Duration::from_secs(8),
            )
        };
        assert!(capture(&cfg).is_err());
        assert!(!here.join("events").exists());
        cfg.bundle_id.push_str(".qa");
        let mut data = Trace::new(
            rnkit_game_inspect::Profile {
                capture_id: Some(req.id.clone()),
                os: "android".into(),
                pixels: [720, 1280],
                workload: "full".into(),
                target_hz: 60,
                warmup: 1,
                ..Default::default()
            },
            4,
        );
        for number in 0..4 {
            data.record(rnkit_game_inspect::Frame {
                number,
                interval: 16666,
                ..Default::default()
            });
        }
        data.save(here.join("sample.json"))?;
        assert!(capture(&cfg)?.is_none());
        let received = fs::read(here.join("request.json"))?;
        assert_eq!(CaptureRequest::parse(&received), Some(req.clone()));
        req.verify(&Trace::open(&dest)?, "android")?;
        assert_eq!(
            fs::read_to_string(here.join("events"))?,
            "stopped\nlaunched\nstopped\n"
        );
        let mut timed = req.clone();
        timed.render_timing = true;
        let sample = device
            .capture(
                &cfg,
                here,
                &timed,
                Checks::default(),
                &dest,
                Duration::from_secs(8),
            )?
            .context("missing layer sample")?;
        assert_eq!(sample.hz, 50.);
        assert!(Trace::open(&dest)?.summary().display.is_none());
        assert!(fs::read_to_string(here.join("events"))?.ends_with("launched\nsampled\nstopped\n"));
        Ok(())
    }

    #[test]
    fn virtual_evidence_wins_even_when_a_device_looks_like_usb() {
        let usb = "List of devices attached\nabc123 device usb:1-2 product:sample";
        let mut props = ["", "", "chip", "Phone", "", "36"].map(String::from);
        assert_eq!(classify("abc123", usb, &props), "android_usb");
        assert_eq!(classify("emulator-5554", usb, &props), "android_emulator");
        assert_eq!(classify("other", usb, &props), "android_unclassified");
        props[0] = "1".into();
        assert_eq!(classify("abc123", usb, &props), "android_emulator");
        props[0].clear();
        props[2] = "ranchu".into();
        assert_eq!(classify("abc123", usb, &props), "android_emulator");
        props[2].clear();
        assert_eq!(classify("abc123", usb, &props), "android_unclassified");
    }
    #[test]
    fn a_previous_run_cannot_satisfy_collection() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("rnkit-trace.json");
        let dest = dir.path().join("trace-001.json");
        let req = CaptureRequest {
            id: "case-2".into(),
            frames: 4,
            warmup: 1,
            render_timing: false,
            gpu_passes: false,
            target_hz: None,
        };
        let p = rnkit_game_inspect::Profile {
            capture_id: Some("case-1".into()),
            ..Default::default()
        };
        let mut sample = Trace::new(p, 4);
        sample.save(&file)?;
        let mut calls = 0;
        collect(
            &req,
            &dest,
            Instant::now(),
            Duration::from_secs(3),
            Duration::from_millis(1),
            || {
                calls += 1;
                if calls == 2 {
                    assert!(!dest.exists());
                    sample.profile.capture_id = Some(req.id.clone());
                    sample.save(&file)?;
                }
                read_local(&file, &req)
            },
        )?;
        assert_eq!(calls, 2);
        assert_eq!(Trace::open(dest)?.profile.capture_id, Some(req.id));
        Ok(())
    }
}
