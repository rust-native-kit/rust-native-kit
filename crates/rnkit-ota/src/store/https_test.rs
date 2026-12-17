//! Run with cargo test -p rnkit-ota --features https local_feed -- --ignored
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

#[test]
#[ignore = "uses a local OpenSSL server with an ephemeral test certificate"]
fn local_feed_checks_tls_and_stages_the_signed_bytes() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let web = tmp.path().join("public");
    fs::create_dir_all(web.join("patches"))?;
    let (meta, image) = crate::tests::bundle(11);
    let index = crate::tests::host().index(&meta, true)?;
    fs::write(web.join("latest.json"), &meta)?;
    fs::write(web.join(index.release.url), &image)?;
    let key = tmp.path().join("key.pem");
    let cert = tmp.path().join("cert.pem");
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
    let store = Store::open(tmp.path().join("private"), crate::tests::host())?;
    let feed = format!("https://{address}/");
    assert!(store.check_https(&feed, 0).is_err());
    assert!(store.state()?.pending.is_none());
    // Trust only this test certificate in this client. The production
    // entry point continues to use the default verifier.
    let tls = TlsConfig::builder()
        .root_certs(vec![Certificate::from_pem(&fs::read(cert)?)?].into())
        .build();
    assert_eq!(store.check_tls(&feed, 0, tls.clone())?, Some(11));
    assert_eq!(store.load(11)?, image);
    assert_eq!(store.check_tls(&feed, 0, tls)?, None);
    Ok(())
}
