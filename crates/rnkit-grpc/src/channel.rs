use super::GrpcError;
use bytes::Bytes;
use http::{HeaderMap, Request, Response};
use http_body::{Body as HttpBody, Frame, SizeHint};
use rnkit_network::{NetworkGroup, NetworkSpan, Operation, Outcome, Protocol, SentBytes};
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
    time::Duration,
};
use tonic::body::Body;
use tower_service::Service;
#[cfg(not(target_family = "wasm"))]
type Transport = tonic::transport::Channel;
#[cfg(target_family = "wasm")]
type Transport = tonic_web_wasm_client::Client;

/// Settings shared by all services on one endpoint. Native HTTP/2 keepalive
/// is optional and never sets a deadline on a long-lived stream.
pub struct GrpcEndpoint {
    origin: String,
    connect: Duration,
    ping: Option<(Duration, Duration)>,
    idle: bool,
}
impl GrpcEndpoint {
    pub fn new(origin: impl Into<String>) -> Self {
        Self {
            origin: origin.into(),
            connect: Duration::from_secs(10),
            ping: None,
            idle: false,
        }
    }
    pub fn connect_timeout(mut self, seconds: u32) -> Self {
        self.connect = Duration::from_secs(seconds.into());
        self
    }
    pub fn keep_alive(mut self, interval_seconds: u32, timeout_seconds: u32) -> Self {
        self.ping = Some((
            Duration::from_secs(interval_seconds.into()),
            Duration::from_secs(timeout_seconds.into()),
        ));
        self
    }
    pub fn keep_alive_while_idle(mut self, value: bool) -> Self {
        self.idle = value;
        self
    }
    /// A native channel connects on first use. Browsers require a gRPC-Web endpoint.
    pub fn connect_lazy(self) -> Result<GrpcClient, GrpcError> {
        let uri = self
            .origin
            .parse::<http::Uri>()
            .map_err(|_| GrpcError::InvalidEndpoint)?;
        if !matches!(uri.scheme_str(), Some("https" | "http"))
            || uri.host().is_none_or(str::is_empty)
            || uri.authority().is_none_or(|a| a.as_str().contains('@'))
            || uri.query().is_some()
            || self.origin.contains('#')
            || !matches!(uri.path(), "" | "/")
            || self.connect.is_zero()
            || self.ping.is_some_and(|(i, t)| i.is_zero() || t.is_zero())
        {
            return Err(GrpcError::InvalidEndpoint);
        }
        #[cfg(not(target_family = "wasm"))]
        let inner = {
            use tonic::transport::{ClientTlsConfig, Endpoint};
            tokio::runtime::Handle::try_current().map_err(|_| GrpcError::NoRuntime)?;
            let tls = uri.scheme_str() == Some("https");
            let mut ep = Endpoint::from(uri).connect_timeout(self.connect);
            if tls {
                ep = ep
                    .tls_config(ClientTlsConfig::new().with_webpki_roots())
                    .map_err(|_| GrpcError::Transport)?;
            }
            if let Some((interval, timeout)) = self.ping {
                ep = ep
                    .http2_keep_alive_interval(interval)
                    .keep_alive_timeout(timeout)
                    .keep_alive_while_idle(self.idle);
            }
            ep.connect_lazy()
        };
        #[cfg(target_family = "wasm")]
        let inner = Transport::new(self.origin.trim_end_matches('/').to_owned());
        Ok(GrpcClient { inner })
    }
}

/// Clone the same channel into any number of generated service clients.
/// Keep the client in the host, then return serializable DTOs from #[api].
#[derive(Clone)]
pub struct GrpcClient {
    inner: Transport,
}
impl GrpcClient {
    pub fn new(origin: impl Into<String>) -> Result<Self, GrpcError> {
        GrpcEndpoint::new(origin).connect_lazy()
    }
    /// Use with a generated constructor, e.g. `channel.client(BooksClient::new)`.
    pub fn client<T>(&self, constructor: impl FnOnce(Self) -> T) -> T {
        constructor(self.clone())
    }
    /// Apply a per-request deadline, leaving streaming calls independent.
    pub fn unary<T>(message: T, deadline: Duration) -> tonic::Request<T> {
        let mut request = tonic::Request::new(message);
        request.set_timeout(deadline);
        request
    }
    /// Access the native tonic channel for a library requiring a concrete type.
    #[cfg(not(target_family = "wasm"))]
    pub fn channel(&self) -> tonic::transport::Channel {
        self.inner.clone()
    }
}

type InnerError = <Transport as Service<Request<Body>>>::Error;
type Reply = Result<Response<Body>, InnerError>;
#[cfg(not(target_family = "wasm"))]
type Call = Pin<Box<dyn Future<Output = Reply> + Send>>;
#[cfg(target_family = "wasm")]
type Call = Pin<Box<dyn Future<Output = Reply>>>;
impl Service<Request<Body>> for GrpcClient {
    type Response = Response<Body>;
    type Error = InnerError;
    type Future = Call;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }
    fn call(&mut self, request: Request<Body>) -> Call {
        // No payload observation, counter allocation or frame parsing in release builds.
        if !rnkit_network::ENABLED {
            let result = self.inner.call(request);
            return Box::pin(async move { result.await.map(|response| response.map(Body::new)) });
        }
        let mut span = NetworkSpan::new(Protocol::Grpc, Operation::Call);
        if let Some(method) = request.extensions().get::<tonic::GrpcMethod<'static>>() {
            span = span.method_name(method.method());
        }
        let outbound = Track::Outgoing(span.sent_counter());
        let group = span.group();
        let request = request.map(|body| {
            Body::new(Tracked {
                body,
                track: outbound,
                messages: Messages::new(group),
            })
        });
        let result = self.inner.call(request);
        Box::pin(async move {
            let response = match result.await {
                Ok(value) => value,
                Err(e) => {
                    span.finish(Outcome::Transport, None);
                    return Err(e);
                }
            };
            let mut track = Track::Incoming(Some(span));
            let group = match &track {
                Track::Incoming(Some(s)) => s.group(),
                _ => unreachable!(),
            };
            if !response.status().is_success() {
                track.finish(Outcome::Transport, None);
            } else if let Some(code) = code(response.headers()) {
                track.complete(code);
            } else if response.body().is_end_stream() {
                track.finish(Outcome::Transport, None);
            }
            Ok(response.map(|body| {
                Body::new(Tracked {
                    body,
                    track,
                    messages: Messages::new(group),
                })
            }))
        })
    }
}
fn code(headers: &HeaderMap) -> Option<u16> {
    headers.get("grpc-status")?.to_str().ok()?.parse().ok()
}
enum Track {
    Outgoing(SentBytes),
    Incoming(Option<NetworkSpan>),
}
impl Track {
    fn finish(&mut self, outcome: Outcome, code: Option<u16>) {
        if let Self::Incoming(span) = self
            && let Some(call) = span.take()
        {
            call.finish(outcome, code)
        }
    }
    fn complete(&mut self, code: u16) {
        self.finish(
            match code {
                0 => Outcome::Ok,
                4 => Outcome::Timeout,
                1 => Outcome::Cancelled,
                _ => Outcome::Rejected,
            },
            Some(code),
        )
    }
}
pin_project_lite::pin_project! {
    struct Tracked<B> { #[pin] body:B, track:Track, messages:Messages }
}
impl<B: HttpBody<Data = Bytes>> HttpBody for Tracked<B> {
    type Data = Bytes;
    type Error = B::Error;
    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        let here = self.project();
        let result = here.body.poll_frame(cx);
        match &result {
            Poll::Ready(Some(Ok(frame))) => {
                if let Some(data) = frame.data_ref() {
                    match here.track {
                        Track::Outgoing(counter) => {
                            counter.add(data.len());
                            here.messages.read(data, Operation::Send);
                        }
                        Track::Incoming(Some(span)) => {
                            span.received(data.len());
                            here.messages.read(data, Operation::Receive);
                        }
                        _ => {}
                    }
                } else if let Some(status) = frame.trailers_ref().and_then(code) {
                    here.track.complete(status);
                }
            }
            Poll::Ready(Some(Err(_)) | None) => here.track.finish(Outcome::Transport, None),
            _ => {}
        }
        result
    }
    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }
    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

// Only the five framing bytes are retained. An HTTP DATA frame can split a
// length header, or contain several independent (including empty) messages.
struct Messages {
    group: NetworkGroup,
    header: [u8; 5],
    filled: usize,
    remaining: usize,
}
impl Messages {
    fn new(group: NetworkGroup) -> Self {
        Self {
            group,
            header: [0; 5],
            filled: 0,
            remaining: 0,
        }
    }
    fn read(&mut self, mut data: &[u8], direction: Operation) {
        while !data.is_empty() {
            if self.filled < 5 {
                let n = data.len().min(5 - self.filled);
                self.header[self.filled..self.filled + n].copy_from_slice(&data[..n]);
                self.filled += n;
                data = &data[n..];
                if self.filled < 5 {
                    return;
                }
                self.remaining = u32::from_be_bytes(self.header[1..].try_into().unwrap()) as usize;
            }
            let n = data.len().min(self.remaining);
            data = &data[n..];
            self.remaining -= n;
            if self.remaining == 0 {
                let size = u32::from_be_bytes(self.header[1..].try_into().unwrap()) as usize;
                let mut event = self.group.event(direction);
                if direction == Operation::Send {
                    event.sent(size)
                } else {
                    event.received(size)
                }
                event.finish(Outcome::Ok, None);
                self.filled = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_frames_and_empty_messages_are_counted_individually() {
        let span = NetworkSpan::new(Protocol::Grpc, Operation::Call).label("SplitFrames");
        let mut messages = Messages::new(span.group());
        for chunk in [&[0, 0][..], &[0, 0, 3, 91, 92], &[93, 0, 0, 0, 0, 0]] {
            messages.read(chunk, Operation::Receive)
        }
        assert_eq!(messages.remaining, 0);
        assert_eq!(messages.filled, 0);
        if rnkit_network::ENABLED {
            let received: Vec<_> = rnkit_network::network_events(0, 256)
                .events
                .iter()
                .filter(|r| {
                    r.label.as_deref() == Some("SplitFrames") && r.operation == Operation::Receive
                })
                .map(|r| r.received)
                .collect();
            assert_eq!(received, [3, 0]);
        }
    }
    #[test]
    fn rejects_ambiguous_endpoints_without_opening_a_channel() {
        for origin in [
            "file:///tmp/data",
            "https://host/api",
            "https://name:secret@host",
            "https://host/?token=bad",
        ] {
            assert!(matches!(
                GrpcClient::new(origin),
                Err(GrpcError::InvalidEndpoint)
            ));
        }
    }
}
