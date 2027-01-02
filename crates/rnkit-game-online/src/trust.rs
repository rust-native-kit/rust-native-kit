//! How a client knows that it talks to the right server.
use crate::{ALPN, OnlineError, OnlineResult, identity};
use rustls::{
    DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring as provider, verify_tls13_signature},
    pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime, pem::PemObject},
};
use std::{fmt, io, path::Path, str::FromStr, sync::Arc};

/// SHA-256 of a server certificate, written as 64 hexadecimal digits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fingerprint(pub [u8; 32]);
impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&identity::to_hex(&self.0))
    }
}
impl FromStr for Fingerprint {
    type Err = OnlineError;
    fn from_str(text: &str) -> OnlineResult<Self> {
        identity::from_hex(text.trim())
            .map(Self)
            .ok_or_else(|| OnlineError::Certificate("a fingerprint has 64 hex digits".into()))
    }
}

/// Which server a client accepts.
#[derive(Clone, Debug)]
pub enum Trust {
    /// A certificate for the name of the server from a public authority.
    Public,
    /// Exactly this certificate, for a server that made its own.
    Pinned(Fingerprint),
}

/// The certificate and private key of a server.
pub struct Certificate {
    chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
}
fn bad(e: impl fmt::Display) -> OnlineError {
    OnlineError::Certificate(format!("certificate: {e}"))
}
impl Certificate {
    /// PEM files, for example from Let's Encrypt.
    pub fn from_files(chain: impl AsRef<Path>, key: impl AsRef<Path>) -> OnlineResult<Self> {
        let chain = CertificateDer::pem_file_iter(chain)
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(bad)?;
        if chain.is_empty() {
            return Err(bad("the file holds no certificate"));
        }
        let key = PrivateKeyDer::from_pem_file(key).map_err(bad)?;
        Ok(Self { chain, key })
    }
    /// Read `server.crt` and `server.key` in a private folder, or create them
    /// there. The fingerprint stays the same as long as the files do. Give it
    /// to the clients as [`Trust::Pinned`].
    pub fn load_or_create(folder: impl AsRef<Path>) -> OnlineResult<Self> {
        let folder = folder.as_ref();
        let (chain, key) = (folder.join("server.crt"), folder.join("server.key"));
        if !chain.exists() && !key.exists() {
            std::fs::create_dir_all(folder)?;
            let made =
                rcgen::generate_simple_self_signed(["rnkit-game".to_owned()]).map_err(bad)?;
            write_private(&key, made.signing_key.serialize_pem().as_bytes())?;
            rnkit_game_save::atomic_write(&chain, made.cert.pem().as_bytes())?;
        }
        Self::from_files(chain, key)
    }
    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint(identity::fingerprint(&self.chain[0]))
    }
    pub(crate) fn server(self) -> OnlineResult<quinn::ServerConfig> {
        let mut tls = rustls::ServerConfig::builder_with_provider(crypto())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(bad)?
            .with_no_client_auth()
            .with_single_cert(self.chain, self.key)
            .map_err(bad)?;
        tls.alpn_protocols = vec![ALPN.to_vec()];
        let quic = quinn::crypto::rustls::QuicServerConfig::try_from(tls).map_err(bad)?;
        let mut config = quinn::ServerConfig::with_crypto(Arc::new(quic));
        config.transport_config(Arc::new(crate::transport(true)));
        Ok(config)
    }
}
fn crypto() -> Arc<CryptoProvider> {
    Arc::new(provider::default_provider())
}

/// Readable by the owner alone. Never replaces an existing file.
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

impl Trust {
    pub(crate) fn client(&self) -> OnlineResult<quinn::ClientConfig> {
        let builder = rustls::ClientConfig::builder_with_provider(crypto())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(bad)?;
        let mut tls = match self {
            Self::Public => builder
                .with_root_certificates(rustls::RootCertStore {
                    roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
                })
                .with_no_client_auth(),
            Self::Pinned(print) => builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(Pin {
                    print: *print,
                    crypto: crypto(),
                }))
                .with_no_client_auth(),
        };
        tls.alpn_protocols = vec![ALPN.to_vec()];
        let quic = quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(bad)?;
        let mut config = quinn::ClientConfig::new(Arc::new(quic));
        config.transport_config(Arc::new(crate::transport(false)));
        Ok(config)
    }
}

/// Accept one certificate by its fingerprint. The handshake still proves that
/// the server owns the matching private key.
#[derive(Debug)]
struct Pin {
    print: Fingerprint,
    crypto: Arc<CryptoProvider>,
}
impl ServerCertVerifier for Pin {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if identity::fingerprint(certificate) == self.print.0 {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::CertificateError::ApplicationVerificationFailure.into())
        }
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        // QUIC always uses TLS 1.3.
        Err(rustls::Error::General("TLS 1.3 only".into()))
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            certificate,
            signature,
            &self.crypto.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.crypto
            .signature_verification_algorithms
            .supported_schemes()
    }
}
