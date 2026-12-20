//! Run with cargo test -p rnkit-ota --features https,host local_feed -- --ignored
use super::*;
use std::{
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    thread,
};
use ureq::tls::{Certificate, TlsConfig};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn serve(dir: &Path) -> Result<(Server, String, TlsConfig)> {
    let web = dir.join("public");
    fs::create_dir_all(web.join("patches"))?;
    let key = dir.join("key.pem");
    let cert = dir.join("cert.pem");
    let status = Command::new("openssl")
        .args([
            "req",
            "-new",
            "-x509",
            "-nodes",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:prime256v1",
            "-days",
            "1",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=IP:127.0.0.1",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-keyout",
        ])
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .status()?;
    ensure!(status.success(), "could not create test certificate");
    let address = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    let mut server = Server(
        Command::new("openssl")
            .current_dir(web)
            .args([
                "s_server",
                "-quiet",
                "-WWW",
                "-accept",
                &address.to_string(),
                "-key",
            ])
            .arg(&key)
            .arg("-cert")
            .arg(&cert)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let start = Instant::now();
    while TcpStream::connect(address).is_err() {
        ensure!(
            server.0.try_wait()?.is_none() && start.elapsed().as_secs() < 5,
            "test server did not start"
        );
        thread::sleep(Duration::from_millis(20));
    }
    let feed = format!("https://{address}/");
    // Trust only this test certificate in this client. The production
    // entry point continues to use the default verifier.
    let tls = TlsConfig::builder()
        .root_certs(vec![Certificate::from_pem(&fs::read(cert)?)?].into())
        .build();
    Ok((server, feed, tls))
}

fn publish(dir: &Path, meta: &[u8], image: &[u8]) -> Result<()> {
    let web = dir.join("public");
    let index = crate::tests::host().index(meta, true)?;
    fs::write(web.join(index.release.url), image)?;
    fs::write(web.join("latest.json"), meta)?;
    Ok(())
}

#[test]
#[ignore = "uses a local OpenSSL server with an ephemeral test certificate"]
fn local_feed_checks_tls_and_stages_the_signed_bytes() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let (_server, feed, tls) = serve(tmp.path())?;
    let store = Store::open(tmp.path().join("private"), crate::tests::host())?;
    let (meta, image) = crate::tests::bundle(11);
    publish(tmp.path(), &meta, &image)?;
    assert!(store.check_https(&feed, 0).is_err());
    assert!(store.state()?.pending.is_none());
    assert_eq!(store.check_tls(&feed, 0, tls.clone())?, Some(11));
    assert_eq!(store.load(11)?, image);
    assert_eq!(store.check_tls(&feed, 0, tls)?, None);
    Ok(())
}

#[cfg(feature = "host")]
#[test]
#[ignore = "uses local OpenSSL and the full ten-second trial"]
fn local_feed_confirms_a_screen_then_recovers_it_offline() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let (server, feed, tls) = serve(tmp.path())?;
    let open = || Store::open(tmp.path().join("private"), crate::tests::host());
    let mount = || {
        let mut ui = rnkit_runtime::Runtime::new(rnkit_test::TestRenderer::default());
        ui.mount(rnkit_components::text("Bundled"));
        ui
    };
    let store = open()?;
    let (meta, image) = crate::tests::button_bundle(11, "Stable", false);
    publish(tmp.path(), &meta, &image)?;
    {
        let bundled = store.activate()?;
        assert_eq!(store.check_tls(&feed, 0, tls.clone())?, Some(11));
        assert!(!bundled.is_patch());
    }
    {
        let mut launch = open()?.activate()?;
        assert!(launch.on_trial());
        let ui = mount();
        assert!(ui.renderer().buttons("Stable").next().is_some());
        launch.first_frame_presented()?;
        assert!(launch.confirm().is_err());
        thread::sleep(Duration::from_secs(10));
        launch.confirm()?;
        assert!(!launch.on_trial());

        let (meta, image) = crate::tests::button_bundle(12, "Broken", true);
        publish(tmp.path(), &meta, &image[..image.len() / 2])?;
        assert!(store.check_tls(&feed, 0, tls.clone()).is_err());
        assert_eq!(store.state()?.confirmed, Some(11));
        assert!(store.state()?.pending.is_none());
        publish(tmp.path(), &meta, &image)?;
        assert_eq!(store.check_tls(&feed, 0, tls)?, Some(12));
        assert_eq!(launch.code_version(), 11);
    }
    drop(server);
    {
        let mut launch = open()?.activate()?;
        assert_eq!(launch.code_version(), 12);
        let mut ui = mount();
        launch.first_frame_presented()?;
        let id = ui
            .renderer()
            .buttons("Broken")
            .next()
            .expect("trial button");
        assert!(ui.press(id));
        assert_eq!(ui.renderer().labels(), ["Bundled"]);
        launch.reject_failed()?;
    }
    let recovered = open()?.activate()?;
    assert_eq!(recovered.code_version(), 11);
    assert!(!recovered.on_trial());
    let mut ui = mount();
    let id = ui
        .renderer()
        .buttons("Stable")
        .next()
        .expect("restored button");
    assert!(ui.press(id));
    assert!(ui.renderer().buttons("Stable").next().is_some());
    Ok(())
}
