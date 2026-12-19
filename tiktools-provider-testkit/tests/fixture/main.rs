use tiktools_provider_sdk::{Frame, Session};

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let (mut session, _) = Session::accept("fixture").await?;
    session.send(Frame::Room { room_id: None }).await?;
    Session::closed().await;
    Ok(())
}
