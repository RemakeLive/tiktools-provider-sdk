//! Minimal provider process entry point. Standard output is reserved for IPC.
#![forbid(unsafe_code)]
pub use api::frame::{Frame, Request};
use std::io;
pub use tiktools_provider_api as api;
use tokio::io::{stdin, stdout, Stdout};

pub struct Session {
    output: Stdout,
}
impl Session {
    pub async fn accept(id: &str) -> io::Result<(Self, Request)> {
        let mut session = Self { output: stdout() };
        session
            .send(Frame::Hello {
                id: id.into(),
                protocol: api::frame::PROTOCOL,
            })
            .await?;
        let request = api::frame::read(&mut stdin()).await?;
        Ok((session, request))
    }
    /// Wait for the host to close the request pipe. Call after accepting
    /// a stream, alongside the event loop. Protocol v1 has one request.
    pub async fn closed() {
        use tokio::io::AsyncReadExt;
        let _ = stdin().read_u8().await;
    }
    pub async fn send(&mut self, frame: Frame) -> io::Result<()> {
        api::frame::write(&mut self.output, &frame).await
    }
    pub async fn ingest(
        &mut self,
        messages: Vec<api::live::PlatformIngestMessage>,
    ) -> io::Result<()> {
        if messages.len() > api::live::MAX_BATCH_MESSAGES || messages.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid batch size",
            ));
        }
        self.send(Frame::Ingest {
            batch: api::live::LiveIngestBatch::new(messages),
        })
        .await
    }
}

/// Run one host request. The handler owns shutdown so providers can flush
/// pending events when the host closes the request pipe.
pub async fn serve(
    id: &str,
    handle: impl std::ops::AsyncFnOnce(Session, Request) -> io::Result<()>,
) -> io::Result<()> {
    let (session, request) = Session::accept(id).await?;
    handle(session, request).await
}

impl Session {
    /// Serve a live.ingest subscription until EOF or a transport failure.
    pub async fn subscribe(
        mut self,
        request: Request,
        handle: impl std::ops::AsyncFnOnce(
            &mut Session,
            String,
            String,
        ) -> Result<(), api::ProviderError>,
    ) -> io::Result<()> {
        let result = match request {
            Request::Subscribe { stream, channel }
                if valid_stream(&stream)
                    && !channel.is_empty()
                    && channel.len() <= 256
                    && channel.trim() == channel
                    && !channel.chars().any(char::is_control) =>
            {
                tokio::select! {
                    biased;
                    () = Self::closed() => return Ok(()),
                    result = handle(&mut self, stream, channel) => result,
                }
            }
            _ => Err(api::ProviderError::Task(
                "expected a valid subscription".into(),
            )),
        };
        match result {
            Ok(()) => Ok(()),
            Err(error) => self.send(Frame::Failure { error }).await,
        }
    }
}

fn valid_stream(stream: &str) -> bool {
    !stream.is_empty()
        && stream.len() <= api::live::MAX_STREAM_CHARS
        && stream
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_ids_follow_the_host_contract() {
        assert!(valid_stream("room-1.test_2"));
        assert!(!valid_stream(""));
        assert!(!valid_stream("room\n"));
        assert!(!valid_stream(&"a".repeat(api::live::MAX_STREAM_CHARS + 1)));
    }
}
