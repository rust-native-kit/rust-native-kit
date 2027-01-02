//! Who a player is. Either a login service vouches for them with a signed
//! ticket, or their device proves that it owns a key.
use crate::{OnlineError, OnlineResult};
use ring::{
    digest, hmac,
    rand::{SecureRandom, SystemRandom},
    signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey},
};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Stable name of a player, unique within a game. Never shown to others by
/// this package.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Account(Arc<str>);
impl Account {
    /// 1 to 128 visible ASCII characters without spaces.
    pub fn new(name: impl AsRef<str>) -> Option<Self> {
        let name = name.as_ref();
        ((1..=128).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_graphic()))
            .then(|| Self(name.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a client shows to sign in.
#[derive(Clone, Serialize, Deserialize)]
pub enum Credential {
    /// From [`TicketKey::issue`], or in a form that [`Gate::check_with`] knows.
    Ticket(Vec<u8>),
    Device {
        public: [u8; 32],
        proof: Vec<u8>,
    },
}
// Never print a secret by accident.
impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Ticket(_) => "Ticket(..)",
            Self::Device { .. } => "Device(..)",
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.is_ascii() {
        return None;
    }
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok())
        .collect()
}
fn unix(now: SystemTime) -> u64 {
    now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Shared secret of a login service and its game servers. Never put it into
/// the game itself.
#[derive(Clone)]
pub struct TicketKey {
    game: Arc<str>,
    key: hmac::Key,
}
#[derive(Serialize, Deserialize)]
struct Claims {
    game: String,
    account: String,
    expires: u64,
}
impl TicketKey {
    /// `game` keeps tickets of one game out of another with the same secret.
    /// Use 32 or more random bytes, for example from [`Self::random_secret`].
    pub fn new(game: impl Into<Arc<str>>, secret: &[u8]) -> OnlineResult<Self> {
        if secret.len() < 32 {
            return Err(OnlineError::Certificate(
                "a ticket secret needs at least 32 random bytes".into(),
            ));
        }
        Ok(Self {
            game: game.into(),
            key: hmac::Key::new(hmac::HMAC_SHA256, secret),
        })
    }
    pub fn random_secret() -> OnlineResult<[u8; 32]> {
        let mut secret = [0; 32];
        SystemRandom::new()
            .fill(&mut secret)
            .map_err(|_| std::io::Error::other("no secure random numbers"))?;
        Ok(secret)
    }
    /// Call this in the login service after checking who somebody is. The
    /// ticket is good for any number of connections until it expires.
    pub fn issue(&self, account: &Account, lifetime: Duration) -> OnlineResult<Vec<u8>> {
        self.issue_at(account, lifetime, SystemTime::now())
    }
    fn issue_at(
        &self,
        account: &Account,
        life: Duration,
        now: SystemTime,
    ) -> OnlineResult<Vec<u8>> {
        let claims = crate::encode(&Claims {
            game: self.game.to_string(),
            account: account.as_str().to_owned(),
            expires: unix(now).saturating_add(life.as_secs()),
        })?;
        let mut ticket = hmac::sign(&self.key, &claims).as_ref().to_vec();
        ticket.extend(claims);
        Ok(ticket)
    }
    pub fn check(&self, ticket: &[u8]) -> Option<Account> {
        self.check_at(ticket, SystemTime::now())
    }
    fn check_at(&self, ticket: &[u8], now: SystemTime) -> Option<Account> {
        let (tag, claims) = ticket.split_at_checked(32)?;
        // Constant time, and before anything in the claims is read.
        hmac::verify(&self.key, claims, tag).ok()?;
        let claims: Claims = crate::decode(claims).ok()?;
        (*claims.game == *self.game && unix(now) < claims.expires)
            .then(|| Account::new(claims.account))
            .flatten()
    }
}

/// An identity that lives on one device and needs no login service. Whoever
/// loses the file loses the account, so offer a real login for anything that
/// matters.
#[derive(Clone)]
pub struct DeviceKey {
    pair: Arc<Ed25519KeyPair>,
}
impl DeviceKey {
    /// Read the key at a path in the private data folder of the app, or create
    /// one there.
    pub fn load_or_create(path: impl AsRef<Path>) -> OnlineResult<Self> {
        let path = path.as_ref();
        let bytes = match rnkit_game_save::read_bounded(path, 4096) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let made = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
                    .map_err(|_| std::io::Error::other("no secure random numbers"))?;
                crate::trust::write_private(path, made.as_ref())?;
                made.as_ref().to_vec()
            }
            Err(e) => return Err(e.into()),
        };
        let pair = Ed25519KeyPair::from_pkcs8(&bytes).map_err(|_| {
            OnlineError::Certificate(format!("{} is not a device key", path.display()))
        })?;
        Ok(Self {
            pair: Arc::new(pair),
        })
    }
    pub fn account(&self) -> Account {
        device_account(self.pair.public_key().as_ref())
    }
    /// Sign what only this very connection knows. A captured proof is useless
    /// on any other connection.
    pub(crate) fn credential(&self, binding: &[u8; 32]) -> Credential {
        let mut public = [0; 32];
        public.copy_from_slice(self.pair.public_key().as_ref());
        Credential::Device {
            public,
            proof: self.pair.sign(&signed(binding)).as_ref().to_vec(),
        }
    }
}
fn signed(binding: &[u8; 32]) -> Vec<u8> {
    [b"rnkit device sign-in v1".as_slice(), binding].concat()
}
fn device_account(public: &[u8]) -> Account {
    let name = format!(
        "device:{}",
        hex(digest::digest(&digest::SHA256, public).as_ref())
    );
    Account::new(name).expect("short and visible")
}

type Check = dyn Fn(&[u8]) -> Option<Account> + Send + Sync;
/// Who may enter. Without any method, nobody can.
#[derive(Clone, Default)]
pub struct Gate {
    tickets: Option<TicketKey>,
    custom: Option<Arc<Check>>,
    devices: bool,
}
impl Gate {
    pub fn tickets(key: TicketKey) -> Self {
        Self {
            tickets: Some(key),
            ..Self::default()
        }
    }
    /// Anyone with the game, each with the identity of their device.
    pub fn devices() -> Self {
        Self {
            devices: true,
            ..Self::default()
        }
    }
    #[must_use]
    pub fn and_devices(mut self) -> Self {
        self.devices = true;
        self
    }
    /// Check tickets of another login system. Runs outside the game loop and
    /// may take a moment, but give up after a few seconds.
    #[must_use]
    pub fn check_with(
        mut self,
        check: impl Fn(&[u8]) -> Option<Account> + Send + Sync + 'static,
    ) -> Self {
        self.custom = Some(Arc::new(check));
        self
    }
    pub(crate) fn admit(&self, credential: &Credential, binding: &[u8; 32]) -> Option<Account> {
        let account = match credential {
            Credential::Ticket(ticket) => self
                .tickets
                .as_ref()
                .and_then(|key| key.check(ticket))
                .or_else(|| self.custom.as_ref()?(ticket))?,
            Credential::Device { public, proof } => {
                if !self.devices {
                    return None;
                }
                UnparsedPublicKey::new(&ED25519, public)
                    .verify(&signed(binding), proof)
                    .ok()?;
                return Some(device_account(public));
            }
        };
        // A ticket must not take over an account that belongs to a device.
        (!account.as_str().starts_with("device:")).then_some(account)
    }
}

pub(crate) fn fingerprint(bytes: &[u8]) -> [u8; 32] {
    let mut out = [0; 32];
    out.copy_from_slice(digest::digest(&digest::SHA256, bytes).as_ref());
    out
}
pub(crate) fn to_hex(bytes: &[u8]) -> String {
    hex(bytes)
}
pub(crate) fn from_hex(text: &str) -> Option<[u8; 32]> {
    unhex(text)?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickets_expire_and_cannot_be_changed_or_moved() {
        let secret = TicketKey::random_secret().unwrap();
        let key = TicketKey::new("farm", &secret).unwrap();
        let mina = Account::new("mina").unwrap();
        let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
        let ticket = key.issue_at(&mina, Duration::from_secs(60), now).unwrap();
        let later = |s| now + Duration::from_secs(s);
        assert_eq!(key.check_at(&ticket, later(59)), Some(mina));
        assert_eq!(key.check_at(&ticket, later(60)), None);
        for i in 0..ticket.len() {
            let mut bad = ticket.clone();
            bad[i] ^= 1;
            assert_eq!(key.check_at(&bad, now), None, "byte {i}");
            assert_eq!(key.check_at(&ticket[..i], now), None);
        }
        let other = TicketKey::new("chess", &secret).unwrap();
        assert_eq!(other.check_at(&ticket, now), None);
        assert!(TicketKey::new("farm", b"short").is_err());
        assert!(Account::new("two words").is_none() && Account::new("").is_none());
    }

    #[test]
    fn a_device_keeps_its_account_and_its_proof_fits_one_connection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("device.key");
        let key = DeviceKey::load_or_create(&path).unwrap();
        let again = DeviceKey::load_or_create(&path).unwrap();
        assert_eq!(key.account(), again.account());
        let proof = key.credential(&[7; 32]);
        let open = Gate::devices();
        assert_eq!(open.admit(&proof, &[7; 32]), Some(key.account()));
        assert_eq!(open.admit(&proof, &[8; 32]), None);
        assert_eq!(Gate::default().admit(&proof, &[7; 32]), None);
        // Nobody can claim a device account through another way in.
        let name = key.account();
        let loose = Gate::default().check_with(move |_| Some(name.clone()));
        assert_eq!(loose.admit(&Credential::Ticket(vec![1]), &[7; 32]), None);
        std::fs::write(&path, b"broken").unwrap();
        assert!(DeviceKey::load_or_create(&path).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = dir.path().join("fresh.key");
            DeviceKey::load_or_create(&path).unwrap();
            let mode = std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }
}
