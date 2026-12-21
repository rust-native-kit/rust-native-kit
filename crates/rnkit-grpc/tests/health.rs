#![cfg(not(target_family = "wasm"))]
use rnkit_grpc::{GrpcClient, GrpcEndpoint};
use rnkit_network::{Operation, Outcome};
use std::time::Duration;
use tonic_health::pb::{HealthCheckRequest, health_client::HealthClient};

#[tokio::test]
async fn generated_tonic_unary_and_stream_share_a_channel() {
    let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", server.local_addr().unwrap());
    let (reporter, service) = tonic_health::server::health_reporter();
    let worker = tokio::spawn(async move {
        tonic::transport::Server::builder()
            .add_service(service)
            .serve_with_incoming(tokio_stream::wrappers::TcpListenerStream::new(server))
            .await
            .unwrap();
    });
    let channel = GrpcEndpoint::new(origin)
        .connect_timeout(3)
        .keep_alive(20, 10)
        .connect_lazy()
        .unwrap();
    let mut client = channel.client(HealthClient::new);
    let mut stream = client
        .watch(HealthCheckRequest::default())
        .await
        .unwrap()
        .into_inner();
    assert_eq!(stream.message().await.unwrap().unwrap().status, 1);
    let request = GrpcClient::unary(HealthCheckRequest::default(), Duration::from_secs(2));
    assert_eq!(
        channel
            .client(HealthClient::new)
            .check(request)
            .await
            .unwrap()
            .into_inner()
            .status,
        1
    );
    reporter
        .set_service_status("", tonic_health::ServingStatus::NotServing)
        .await;
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(1), stream.message())
            .await
            .unwrap()
            .unwrap()
            .unwrap()
            .status,
        2
    );
    let err = client
        .check(HealthCheckRequest {
            service: "private-service".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(err.code(), tonic::Code::NotFound);
    drop(stream);
    if rnkit_network::ENABLED {
        let log = rnkit_network::network_events(0, 256).events;
        assert!(
            log.iter().any(|x| x.operation == Operation::Call
                && x.status == Some(0)
                && x.label.as_deref() == Some("Check")
                && x.received > 0
                && x.sent > 0),
            "{log:?}"
        );
        assert!(
            log.iter()
                .any(|x| x.outcome == Outcome::Rejected && x.status == Some(5))
        );
        assert!(
            log.iter()
                .any(|x| x.outcome == Outcome::Cancelled && x.label.as_deref() == Some("Watch"))
        );
        assert!(!format!("{log:?}").contains("private-service"));
    }
    worker.abort();
}
