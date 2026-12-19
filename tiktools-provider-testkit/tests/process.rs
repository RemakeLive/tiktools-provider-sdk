use std::{io::ErrorKind, path::Path, time::Duration};
use tiktools_provider_api::frame::{Frame, Request};
use tiktools_provider_testkit::ProviderProbe;

const TIMEOUT: Duration = Duration::from_secs(10);

#[tokio::test]
async fn verifies_identity_and_observes_clean_exit() {
    let binary = Path::new(env!("CARGO_BIN_EXE_provider-probe-fixture"));
    let request = || Request::Subscribe {
        stream: "test".into(),
        channel: "demo".into(),
    };
    let error = ProviderProbe::start(binary, "wrong", request(), TIMEOUT)
        .await
        .err()
        .expect("unexpected provider identity must be rejected");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    let mut probe = ProviderProbe::start(binary, "fixture", request(), TIMEOUT)
        .await
        .unwrap();
    assert!(matches!(
        probe.next_frame().await.unwrap(),
        Frame::Room { room_id: None }
    ));
    probe.finish().await.unwrap();
}
