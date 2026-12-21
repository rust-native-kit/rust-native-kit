use super::{ApiError, TransferDirection as Direction, TransferProgress};
use bytes::Bytes;
use futures_util::{StreamExt, lock::Mutex as Gate};
use reqwest::{
    Client, Method,
    header::{AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};
use rnkit_network::{NetworkSpan, Operation, Outcome, Protocol};
use serde::{Serialize, de::DeserializeOwned};
#[cfg(not(target_family = "wasm"))]
use std::sync::OnceLock;
use std::{
    borrow::Cow,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};
use url::Url;

type Progress = Arc<dyn Fn(TransferProgress) + Send + Sync>;
#[cfg(not(target_family = "wasm"))]
type Refresh = Pin<Box<dyn Future<Output = Result<String, ApiError>> + Send>>;
#[cfg(target_family = "wasm")]
type Refresh = Pin<Box<dyn Future<Output = Result<String, ApiError>>>>;

struct Credentials {
    token: Option<HeaderValue>,
    generation: u64,
    account: u64,
}
struct Auth {
    current: Mutex<Credentials>,
    refresh: Box<dyn Fn() -> Refresh + Send + Sync>,
    gate: Gate<()>,
}
/// A shared access token with single-flight refresh. Create one per account.
/// Refresh callbacks must use a separate, unauthenticated request.
#[derive(Clone)]
pub struct BearerSession(Arc<Auth>);

fn bearer(token: &str) -> Result<HeaderValue, ApiError> {
    if token.is_empty() || token.bytes().any(|b| b.is_ascii_whitespace()) {
        return Err(ApiError::Authentication);
    }
    let mut value =
        HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| ApiError::InvalidHeader)?;
    value.set_sensitive(true);
    Ok(value)
}
impl BearerSession {
    /// Return a new access token when a GET or HEAD receives a 401.
    pub fn new<F>(
        token: &str,
        refresh: impl Fn() -> F + Send + Sync + 'static,
    ) -> Result<Self, ApiError>
    where
        F: Future<Output = Result<String, ApiError>> + RefreshFuture + 'static,
    {
        Ok(Self(Arc::new(Auth {
            current: Mutex::new(Credentials {
                token: Some(bearer(token)?),
                generation: 0,
                account: 0,
            }),
            refresh: Box::new(move || Box::pin(refresh())),
            gate: Gate::new(()),
        })))
    }
    /// Invalidate this session. A late refresh cannot sign in again.
    pub fn clear(&self) {
        let mut c = self.0.current.lock().unwrap_or_else(|p| p.into_inner());
        c.token = None;
        c.account += 1;
    }
    fn credentials(&self) -> Result<(HeaderValue, u64, u64), ApiError> {
        let c = self.0.current.lock().unwrap_or_else(|p| p.into_inner());
        Ok((
            c.token.clone().ok_or(ApiError::SessionChanged)?,
            c.generation,
            c.account,
        ))
    }
    async fn renew(&self, generation: u64, account: u64) -> Result<(), ApiError> {
        let _guard = self.0.gate.lock().await;
        let (_, current, owner) = self.credentials()?;
        if account != owner {
            return Err(ApiError::SessionChanged);
        }
        if current != generation {
            return Ok(());
        }
        let token = bearer(&(self.0.refresh)().await?)?;
        let mut c = self.0.current.lock().unwrap_or_else(|p| p.into_inner());
        if c.account != account {
            return Err(ApiError::SessionChanged);
        }
        c.token = Some(token);
        c.generation += 1;
        Ok(())
    }
}

#[doc(hidden)]
#[cfg(not(target_family = "wasm"))]
pub trait RefreshFuture: Send {}
#[cfg(not(target_family = "wasm"))]
impl<T: Send> RefreshFuture for T {}
#[doc(hidden)]
#[cfg(target_family = "wasm")]
pub trait RefreshFuture {}
#[cfg(target_family = "wasm")]
impl<T> RefreshFuture for T {}

// Keep static construction cheap and share the first real pool even if
// a service clones its client before making any requests.
#[cfg(not(target_family = "wasm"))]
type Transport = Arc<Mutex<Option<(u32, Client)>>>;
#[cfg(not(target_family = "wasm"))]
struct Pool(OnceLock<Transport>);

#[cfg(not(target_family = "wasm"))]
impl Clone for Pool {
    fn clone(&self) -> Self {
        Self(OnceLock::from(
            self.0.get_or_init(Transport::default).clone(),
        ))
    }
}

/// A reusable client with a single origin. Configure it once near the host's
/// API functions. A leading slash is relative to the base path, not the host.
#[derive(Clone)]
pub struct ApiClient {
    base: Option<Cow<'static, str>>,
    seconds: u32,
    connect_seconds: u32,
    retries: u8,
    max_bytes: usize,
    #[cfg(not(target_family = "wasm"))]
    pool: Pool,
}
impl ApiClient {
    /// Requests default to 30 seconds per attempt, 16 MiB and no retries.
    pub const fn new(base: &'static str) -> Self {
        Self {
            base: Some(Cow::Borrowed(base)),
            seconds: 30,
            connect_seconds: 10,
            retries: 0,
            max_bytes: 16 * 1024 * 1024,
            #[cfg(not(target_family = "wasm"))]
            pool: Pool(OnceLock::new()),
        }
    }
    pub fn from_url(base: impl Into<String>) -> Self {
        Self {
            base: Some(Cow::Owned(base.into())),
            ..Self::new("")
        }
    }
    /// For explicit absolute storage URLs, with no inherited token.
    pub fn signed_urls() -> Self {
        let mut client = Self::new("");
        client.base = None;
        client
    }
    /// Per-attempt deadline in seconds, including reading the body.
    pub const fn timeout(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }
    /// Native connection deadline. Browsers control connection establishment.
    pub const fn connect_timeout(mut self, seconds: u32) -> Self {
        self.connect_seconds = seconds;
        self
    }
    /// Extra attempts for GET and HEAD only. At most five.
    pub const fn retry(mut self, count: u8) -> Self {
        self.retries = if count > 5 { 5 } else { count };
        self
    }
    pub const fn max_response_bytes(mut self, bytes: usize) -> Self {
        self.max_bytes = bytes;
        self
    }
    pub fn get(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::GET, path.as_ref())
    }
    pub fn post(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::POST, path.as_ref())
    }
    pub fn put(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::PUT, path.as_ref())
    }
    pub fn patch(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::PATCH, path.as_ref())
    }
    pub fn delete(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::DELETE, path.as_ref())
    }
    pub fn head(&self, path: impl AsRef<str>) -> ApiRequest<'_> {
        self.request(Method::HEAD, path.as_ref())
    }
    fn request(&self, method: Method, path: &str) -> ApiRequest<'_> {
        ApiRequest {
            client: self,
            method,
            url: self.resolve(path),
            headers: HeaderMap::new(),
            data: None,
            progress: None,
            auth: None,
            label: "",
        }
    }
    fn resolve(&self, path: &str) -> Result<Url, ApiError> {
        let parse = |text: &str| {
            let u = Url::parse(text).map_err(|_| ApiError::InvalidUrl)?;
            if !matches!(u.scheme(), "https" | "http")
                || u.host().is_none()
                || !u.username().is_empty()
                || u.password().is_some()
                || u.fragment().is_some()
            {
                return Err(ApiError::InvalidUrl);
            }
            Ok(u)
        };
        let Some(base) = &self.base else {
            return parse(path);
        };
        let mut root = parse(base)?;
        if root.query().is_some()
            || path.starts_with("//")
            || path.contains(['\\', '#'])
            || path.trim() != path
            || path.chars().any(char::is_control)
        {
            return Err(ApiError::InvalidUrl);
        }
        if !root.path().ends_with('/') {
            root.set_path(&format!("{}/", root.path()));
        }
        let relative = path.strip_prefix('/').unwrap_or(path);
        if Url::parse(relative).is_ok() {
            return Err(ApiError::InvalidUrl);
        }
        let target = root.join(relative).map_err(|_| ApiError::InvalidUrl)?;
        if target.origin() != root.origin() || !target.path().starts_with(root.path()) {
            return Err(ApiError::InvalidUrl);
        }
        Ok(target)
    }
    #[cfg(not(target_family = "wasm"))]
    fn pool(&self) -> Result<Client, ApiError> {
        tokio::runtime::Handle::try_current().map_err(|_| ApiError::NoRuntime)?;
        let pool = self.pool.0.get_or_init(Transport::default);
        let mut cached = pool.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((seconds, client)) = cached.as_ref()
            && *seconds == self.connect_seconds
        {
            return Ok(client.clone());
        }
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(self.connect_seconds.into()))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|_| ApiError::Transport)?;
        *cached = Some((self.connect_seconds, client.clone()));
        Ok(client)
    }
    #[cfg(target_family = "wasm")]
    fn pool(&self) -> Result<Client, ApiError> {
        Ok(Client::new())
    }
}

/// A successful response. Response headers stay in the host by default.
pub struct ApiResponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}
impl ApiResponse {
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, ApiError> {
        serde_json::from_slice(&self.body).map_err(|_| ApiError::Decode)
    }
}

/// A single HTTP operation. Configuration errors are reported on await.
#[must_use]
pub struct ApiRequest<'a> {
    client: &'a ApiClient,
    method: Method,
    url: Result<Url, ApiError>,
    headers: HeaderMap,
    data: Option<Bytes>,
    auth: Option<BearerSession>,
    progress: Option<Progress>,
    label: &'static str,
}
impl ApiRequest<'_> {
    /// Set a short diagnostic name, never a URL or a user identifier.
    pub fn label(mut self, name: &'static str) -> Self {
        self.label = name;
        self
    }
    pub fn header(mut self, name: &str, value: &str) -> Self {
        match (
            HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            (Ok(n), Ok(mut v))
                if n != CONTENT_LENGTH && !matches!(n.as_str(), "transfer-encoding" | "host") =>
            {
                if n == AUTHORIZATION {
                    v.set_sensitive(true);
                }
                self.headers.insert(n, v);
            }
            _ => self.url = Err(ApiError::InvalidHeader),
        }
        self
    }
    pub fn query(mut self, key: &str, value: &str) -> Self {
        if let Ok(u) = &mut self.url {
            u.query_pairs_mut().append_pair(key, value);
        }
        self
    }
    pub fn bearer(mut self, token: &str) -> Self {
        if self.client.base.is_none() {
            self.url = Err(ApiError::Authentication);
            return self;
        }
        match bearer(token) {
            Ok(v) => {
                self.headers.insert(AUTHORIZATION, v);
            }
            Err(e) => self.url = Err(e),
        }
        self
    }
    /// Attach an account-scoped token. Only a read can be replayed after refresh.
    pub fn auth(mut self, auth: &BearerSession) -> Self {
        if self.client.base.is_none() {
            self.url = Err(ApiError::Authentication);
        }
        self.auth = Some(auth.clone());
        self
    }
    /// Serialize JSON and supply its content type.
    pub fn body(mut self, value: impl Serialize) -> Self {
        match serde_json::to_vec(&value) {
            Ok(data) => {
                self.data = Some(data.into());
                self.headers
                    .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
            }
            Err(_) => self.url = Err(ApiError::Encode),
        }
        self
    }
    pub fn upload(mut self, data: impl Into<Bytes>) -> Self {
        self.data = Some(data.into());
        self
    }
    /// Supply a thread-safe receiver. In an RNKit host forward to a Callback.
    pub fn progress(mut self, receive: impl Fn(TransferProgress) + Send + Sync + 'static) -> Self {
        self.progress = Some(Arc::new(receive));
        self
    }
    pub async fn json<T: DeserializeOwned>(self) -> Result<T, ApiError> {
        self.response().await?.json()
    }
    pub async fn bytes(self) -> Result<Vec<u8>, ApiError> {
        Ok(self.response().await?.body)
    }
    pub async fn send(self) -> Result<(), ApiError> {
        self.response().await.map(|_| ())
    }
    pub async fn response(self) -> Result<ApiResponse, ApiError> {
        let url = self.url.as_ref().map_err(|e| *e)?;
        let pool = self.client.pool()?;
        let read = matches!(self.method, Method::GET | Method::HEAD);
        let mut retries = 0u8;
        let mut refreshed = false;
        let mut attempt = 0u8;
        let deadline = Duration::from_secs(self.client.seconds.into());
        loop {
            attempt += 1;
            let mut span = NetworkSpan::new(Protocol::Http, op(&self.method)).label(self.label);
            let mut headers = self.headers.clone();
            let credentials = if let Some(session) = &self.auth {
                let (value, generation, account) = session.credentials()?;
                headers.insert(AUTHORIZATION, value);
                Some((session, generation, account))
            } else {
                None
            };
            let request = pool
                .request(self.method.clone(), url.clone())
                .headers(headers);
            let result = timeout(deadline, self.send_once(request, attempt, &mut span)).await;
            let (outcome, status) = match &result {
                Ok(v) => (Outcome::Ok, Some(v.status)),
                Err(ApiError::Status(n)) => (Outcome::Rejected, Some(*n)),
                Err(ApiError::Timeout) => (Outcome::Timeout, None),
                Err(ApiError::ResponseTooLarge) => (Outcome::TooLarge, None),
                Err(_) => (Outcome::Transport, None),
            };
            span.finish(outcome, status);
            if let Some((session, generation, account)) = credentials {
                session.credentials()?;
                if read && !refreshed && matches!(result, Err(ApiError::Status(401))) {
                    timeout(deadline, session.renew(generation, account)).await?;
                    refreshed = true;
                    continue;
                }
            }
            if read
                && retries < self.client.retries
                && matches!(
                    result,
                    Err(ApiError::Transport | ApiError::Timeout | ApiError::Status(502..=504))
                )
            {
                sleep(Duration::from_millis(100 << retries)).await;
                retries += 1;
                continue;
            }
            return result;
        }
    }
    async fn send_once(
        &self,
        mut request: reqwest::RequestBuilder,
        attempt: u8,
        span: &mut NetworkSpan,
    ) -> Result<ApiResponse, ApiError> {
        if let Some(data) = &self.data {
            let size = data.len();
            #[cfg(not(target_family = "wasm"))]
            if let Some(report) = self.progress.clone() {
                let data = data.clone();
                let sent = span.sent_counter();
                let stream = futures_util::stream::unfold((data, 0usize), move |(data, offset)| {
                    let report = report.clone();
                    let sent = sent.clone();
                    async move {
                        if offset == size {
                            return None;
                        }
                        let end = (offset + 64 * 1024).min(size);
                        let chunk = data.slice(offset..end);
                        sent.add(end - offset);
                        report(TransferProgress {
                            direction: Direction::Upload,
                            bytes: end as u64,
                            total: Some(size as u64),
                            attempt,
                        });
                        Some((Ok::<_, std::io::Error>(chunk), (data, end)))
                    }
                });
                request = request
                    .header(CONTENT_LENGTH, size as u64)
                    .body(reqwest::Body::wrap_stream(stream));
            } else {
                span.sent(size);
                request = request.body(data.clone());
            }
            #[cfg(target_family = "wasm")]
            {
                span.sent(size);
                request = request.body(data.clone());
                if let Some(report) = &self.progress {
                    report(TransferProgress {
                        direction: Direction::Upload,
                        bytes: size as u64,
                        total: Some(size as u64),
                        attempt,
                    });
                }
            }
        }
        let response = request.send().await.map_err(transport)?;
        let status = response.status();
        if !status.is_success() {
            return Err(ApiError::Status(status.as_u16()));
        }
        let headers = response.headers().clone();
        let total = response.content_length();
        if self.method != Method::HEAD
            && total.is_some_and(|len| len > self.client.max_bytes as u64)
        {
            return Err(ApiError::ResponseTooLarge);
        }
        let mut body = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(next) = stream.next().await {
            let chunk = next.map_err(transport)?;
            span.received(chunk.len());
            if chunk.len() > self.client.max_bytes - body.len() {
                return Err(ApiError::ResponseTooLarge);
            }
            body.extend_from_slice(&chunk);
            if let Some(report) = &self.progress {
                report(TransferProgress {
                    direction: Direction::Download,
                    bytes: body.len() as u64,
                    total,
                    attempt,
                });
            }
        }
        Ok(ApiResponse {
            status: status.as_u16(),
            headers,
            body,
        })
    }
}
fn op(method: &Method) -> Operation {
    match *method {
        Method::GET => Operation::Get,
        Method::HEAD => Operation::Head,
        Method::PUT => Operation::Put,
        Method::DELETE => Operation::Delete,
        Method::PATCH => Operation::Patch,
        _ => Operation::Post,
    }
}
fn transport(e: reqwest::Error) -> ApiError {
    if e.is_timeout() {
        ApiError::Timeout
    } else if e.is_builder() {
        ApiError::InvalidHeader
    } else {
        ApiError::Transport
    }
}
async fn sleep(time: Duration) {
    #[cfg(not(target_family = "wasm"))]
    tokio::time::sleep(time).await;
    #[cfg(target_family = "wasm")]
    gloo_timers::future::TimeoutFuture::new(time.as_millis().min(i32::MAX as u128) as u32).await;
}
async fn timeout<T>(
    d: Duration,
    op: impl Future<Output = Result<T, ApiError>>,
) -> Result<T, ApiError> {
    futures_util::pin_mut!(op);
    let timer = sleep(d);
    futures_util::pin_mut!(timer);
    match futures_util::future::select(op, timer).await {
        futures_util::future::Either::Left((r, _)) => r,
        _ => Err(ApiError::Timeout),
    }
}
