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

#[tokio::test]
async fn extended_payloads_require_the_explicit_subscription() {
    use tiktools_provider_api::live::{
        PlatformIngestMessage, EXTENDED_SCHEMA_VERSION, SCHEMA_VERSION,
    };

    let binary = Path::new(env!("CARGO_BIN_EXE_provider-probe-fixture"));
    let mut old = ProviderProbe::start(
        binary,
        "fixture",
        Request::Subscribe {
            stream: "test".into(),
            channel: "extended".into(),
        },
        TIMEOUT,
    )
    .await
    .unwrap();
    assert!(matches!(
        old.next_frame().await.unwrap(),
        Frame::Room { room_id: None }
    ));
    old.finish().await.unwrap();

    let mut extended = ProviderProbe::start(
        binary,
        "fixture",
        Request::SubscribeV2 {
            stream: "test".into(),
            channel: "extended".into(),
        },
        TIMEOUT,
    )
    .await
    .unwrap();
    let Frame::Ingest { batch } = extended.next_frame().await.unwrap() else {
        panic!("extended fixture must return a typed ingest batch");
    };
    assert_eq!(batch.schema_version, EXTENDED_SCHEMA_VERSION);
    assert!(batch.schema_is_supported(EXTENDED_SCHEMA_VERSION));
    assert!(!batch.schema_is_supported(SCHEMA_VERSION));
    let payloads: Vec<_> = batch
        .messages
        .into_iter()
        .map(|message| {
            let PlatformIngestMessage::Event { event, .. } = message else {
                panic!("expected an observed event");
            };
            event.payload
        })
        .collect();
    assert_eq!(payloads.len(), 11);
    assert_eq!(
        payloads,
        tiktools_provider_testkit::extended_live_payloads()
    );
    extended.finish().await.unwrap();
}

#[test]
fn extended_capabilities_match_only_their_own_payloads() {
    use tiktools_provider_api::live::{
        extended_manifest, Capabilities, EXTENDED_SCHEMA_VERSION, SCHEMA_VERSION,
    };

    let flags = [
        "emoteChat",
        "reposts",
        "social",
        "envelopes",
        "control",
        "questions",
        "roomPins",
        "roomNotices",
        "banners",
        "goalUpdates",
        "linkMic",
    ];
    let payloads = tiktools_provider_testkit::extended_live_payloads();
    let defaults = Capabilities::default();
    let legacy_json = serde_json::to_value(&defaults).unwrap();
    assert_eq!(defaults.schema_version(), SCHEMA_VERSION);
    assert!(!extended_manifest(&["live.chat".to_owned()]));

    for (index, flag) in flags.iter().enumerate() {
        assert!(legacy_json.get(flag).is_none());
        let mut enabled = serde_json::Map::new();
        enabled.insert((*flag).to_owned(), serde_json::Value::Bool(true));
        let capabilities: Capabilities =
            serde_json::from_value(serde_json::Value::Object(enabled)).unwrap();
        let allowed = [format!("live.{flag}")];
        assert!(extended_manifest(&allowed));
        assert!(capabilities.within_manifest(&allowed));
        assert!(!capabilities.within_manifest(&[]));
        assert_eq!(capabilities.schema_version(), EXTENDED_SCHEMA_VERSION);
        for (other, payload) in payloads.iter().enumerate() {
            assert_eq!(payload.schema_version(), EXTENDED_SCHEMA_VERSION);
            assert_eq!(payload.permitted_by(&capabilities), index == other);
        }
    }
}
