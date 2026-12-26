use tiktools_provider_api::live::{LiveEventInput, PlatformIngestMessage};
use tiktools_provider_sdk::{Frame, Request, Session};

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let (mut session, request) = Session::accept("fixture").await?;
    match request {
        Request::Subscribe { stream, channel } | Request::SubscribeV2 { stream, channel }
            if channel == "extended" =>
        {
            let messages = tiktools_provider_testkit::extended_live_payloads()
                .into_iter()
                .map(|payload| PlatformIngestMessage::Event {
                    stream: stream.clone(),
                    event: Box::new(LiveEventInput {
                        source_event_id: Some(payload.event_type().to_owned()),
                        payload,
                        occurred_at: None,
                        is_history: false,
                        user: None,
                        extensions: Default::default(),
                    }),
                })
                .collect();
            match session.ingest(messages).await {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => {
                    session.send(Frame::Room { room_id: None }).await?;
                }
                Err(error) => return Err(error),
            }
            Session::closed().await;
            return Ok(());
        }
        _ => {}
    }
    session.send(Frame::Room { room_id: None }).await?;
    Session::closed().await;
    Ok(())
}
