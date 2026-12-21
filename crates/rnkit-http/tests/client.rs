#![cfg(not(target_family = "wasm"))]
use rnkit_http::{ApiClient, ApiError, BearerSession, TransferDirection};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

struct TestServer {
    url: String,
    calls: Arc<Mutex<Vec<Vec<u8>>>>,
    worker: tokio::task::JoinHandle<()>,
}
impl Drop for TestServer {
    fn drop(&mut self) {
        self.worker.abort();
    }
}
impl TestServer {
    async fn start(answer: fn(usize, &str) -> (u16, &'static str)) -> Self {
        let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", socket.local_addr().unwrap());
        let calls = Arc::new(Mutex::new(Vec::new()));
        let log = calls.clone();
        let worker = tokio::spawn(async move {
            while let Ok((mut peer, _)) = socket.accept().await {
                let log = log.clone();
                tokio::spawn(async move {
                    let mut data = vec![];
                    let mut tmp = [0u8; 8192];
                    loop {
                        let n = peer.read(&mut tmp).await.unwrap();
                        if n == 0 {
                            return;
                        }
                        data.extend_from_slice(&tmp[..n]);
                        if let Some(offset) = data.windows(4).position(|b| b == b"\r\n\r\n") {
                            let header = String::from_utf8_lossy(&data[..offset]).to_lowercase();
                            let len = header
                                .lines()
                                .find_map(|line| line.strip_prefix("content-length: "))
                                .map_or(0, |v| v.parse().unwrap());
                            if data.len() >= offset + 4 + len {
                                break;
                            }
                        }
                    }
                    let (status, text) = {
                        let mut log = log.lock().unwrap();
                        let result = answer(log.len(), &String::from_utf8_lossy(&data));
                        log.push(data);
                        result
                    };
                    if status == 0 {
                        tokio::time::sleep(Duration::from_secs(3)).await;
                        return;
                    }
                    let _=peer.write_all(format!("HTTP/1.1 {status} Status\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{text}",text.len()).as_bytes()).await;
                });
            }
        });
        Self { url, calls, worker }
    }
    fn count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

#[tokio::test]
async fn json_path_query_and_upload_progress() {
    let server = TestServer::start(|_, _| (200, r#"{"ok":true}"#)).await;
    let client = ApiClient::from_url(format!("{}/v1", server.url));
    let json: serde_json::Value = client
        .post("/books")
        .query("q", "one & two")
        .body(serde_json::json!({"n":7}))
        .json()
        .await
        .unwrap();
    assert_eq!(json["ok"], true);
    let first = String::from_utf8(server.calls.lock().unwrap()[0].clone()).unwrap();
    assert!(first.starts_with("POST /v1/books?q=one+%26+two "));
    assert!(first.ends_with(r#"{"n":7}"#));
    let events = Arc::new(Mutex::new(vec![]));
    let observed = events.clone();
    ApiClient::signed_urls()
        .put(format!("{}/image?signature=private", server.url))
        .header("content-type", "application/octet-stream")
        .upload(vec![7; 180000])
        .progress(move |p| observed.lock().unwrap().push(p))
        .send()
        .await
        .unwrap();
    assert!(server.calls.lock().unwrap()[1].ends_with(&vec![7; 180000]));
    let events = events.lock().unwrap();
    let sent: Vec<_> = events
        .iter()
        .filter(|p| p.direction == TransferDirection::Upload)
        .map(|p| p.bytes)
        .collect();
    assert_eq!(sent, [65536, 131072, 180000]);
    assert_eq!(
        events.last().unwrap().direction,
        TransferDirection::Download
    );
    assert!(
        !serde_json::to_string(&rnkit_network::network_events(0, 256))
            .unwrap()
            .contains("private")
    );
}
#[tokio::test]
async fn retries_are_read_only_and_bounded() {
    let server = TestServer::start(|i, _| if i == 1 { (200, "ok") } else { (503, "busy") }).await;
    let c = ApiClient::from_url(&server.url).retry(1);
    assert_eq!(c.get("").bytes().await.unwrap(), b"ok");
    for r in [c.post(""), c.put(""), c.delete(""), c.patch("")] {
        assert_eq!(r.send().await, Err(ApiError::Status(503)));
    }
    assert_eq!(server.count(), 6);
    assert_eq!(c.get("").send().await, Err(ApiError::Status(503)));
    assert_eq!(server.count(), 8);
}
#[tokio::test]
async fn token_refresh_is_shared_and_cannot_replay_writes() {
    let server = TestServer::start(|_, data| {
        if data.to_lowercase().contains("authorization: bearer fresh") {
            (200, "ok")
        } else {
            (401, "private")
        }
    })
    .await;
    let c = ApiClient::from_url(&server.url);
    let counter = Arc::new(AtomicUsize::new(0));
    let count = counter.clone();
    let token = BearerSession::new("stale", move || {
        count.fetch_add(1, Ordering::Relaxed);
        async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            Ok("fresh".to_owned())
        }
    })
    .unwrap();
    assert_eq!(
        c.post("").auth(&token).send().await,
        Err(ApiError::Status(401))
    );
    assert_eq!(server.count(), 1);
    let (a, b) = tokio::join!(c.get("").auth(&token).send(), c.get("").auth(&token).send());
    assert_eq!((a, b), (Ok(()), Ok(())));
    assert_eq!(counter.load(Ordering::Relaxed), 1);
    assert_eq!(server.count(), 5);
    token.clear();
    assert_eq!(
        c.get("").auth(&token).send().await,
        Err(ApiError::SessionChanged)
    );
    assert_eq!(server.count(), 5);
}
#[tokio::test]
async fn logout_during_refresh_cannot_reactivate_session() {
    let server = TestServer::start(|_, _| (401, "")).await;
    let client = ApiClient::from_url(&server.url);
    let entered = Arc::new(tokio::sync::Notify::new());
    let started = entered.clone();
    let token = BearerSession::new("stale", move || {
        started.notify_one();
        async {
            tokio::task::yield_now().await;
            Ok("late".to_owned())
        }
    })
    .unwrap();
    let (r, _) = tokio::join!(client.get("").auth(&token).send(), async {
        entered.notified().await;
        token.clear()
    });
    assert_eq!(r, Err(ApiError::SessionChanged));
    assert_eq!(server.count(), 1);
}
#[tokio::test]
async fn malformed_inputs_and_large_or_late_responses_are_errors() {
    let server = TestServer::start(|i, _| match i {
        0 | 1 => (200, "123456"),
        _ => (0, ""),
    })
    .await;
    let c = ApiClient::from_url(format!("{}/v1", server.url))
        .max_response_bytes(5)
        .timeout(1);
    for path in [
        "http://elsewhere",
        "//elsewhere",
        "/../escape",
        "\\\\elsewhere",
        "/x#z",
        "/%2e%2e/x",
        "/%2e./x",
    ] {
        assert_eq!(c.get(path).send().await, Err(ApiError::InvalidUrl));
    }
    assert_eq!(
        c.get("").header("x-test", "a\nb").send().await,
        Err(ApiError::InvalidHeader)
    );
    assert_eq!(
        ApiClient::signed_urls()
            .get(&server.url)
            .bearer("x")
            .send()
            .await,
        Err(ApiError::Authentication)
    );
    assert_eq!(server.count(), 0);
    assert_eq!(c.get("").send().await, Err(ApiError::ResponseTooLarge));
    assert_eq!(
        ApiClient::from_url(&server.url)
            .get("")
            .json::<bool>()
            .await,
        Err(ApiError::Decode)
    );
    assert_eq!(c.get("").send().await, Err(ApiError::Timeout));
    assert_eq!(server.count(), 3);
}

#[tokio::test]
async fn clients_cloned_before_the_first_request_reuse_the_connection() {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = ApiClient::from_url(format!("http://{}/", socket.local_addr().unwrap())).timeout(3);
    let clone = api.clone();
    let peer = tokio::spawn(async move {
        let (mut stream, _) = socket.accept().await.unwrap();
        drop(socket);
        for _ in 0..2 {
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                request.push(stream.read_u8().await.unwrap());
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n42")
                .await
                .unwrap();
        }
    });
    for client in [clone, api] {
        assert_eq!(client.get("answer").json::<i32>().await, Ok(42));
    }
    peer.await.unwrap();
}
