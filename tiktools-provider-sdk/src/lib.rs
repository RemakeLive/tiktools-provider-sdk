//! Minimal provider process entry point. Standard output is reserved for IPC.
#![forbid(unsafe_code)]
pub use api::frame::{Frame, Request};
use std::io;
pub use tiktools_provider_api as api;
use tokio::io::{stdin, stdout, AsyncRead, AsyncWrite, Stdout};

pub struct Session {
    output: Stdout,
    ingest_ceiling: u32,
}
impl Session {
    pub async fn accept(id: &str) -> io::Result<(Self, Request)> {
        let mut output = stdout();
        let request = accept_request(id, &mut stdin(), &mut output).await?;
        let ingest_ceiling = match &request {
            Request::SubscribeV2 { .. } => api::live::EXTENDED_SCHEMA_VERSION,
            _ => api::live::SCHEMA_VERSION,
        };
        Ok((
            Self {
                output,
                ingest_ceiling,
            },
            request,
        ))
    }
    /// Wait for the host to close the request pipe. Call after accepting
    /// a stream, alongside the event loop. Protocol v1 has one request.
    pub async fn closed() {
        use tokio::io::AsyncReadExt;
        let _ = stdin().read_u8().await;
    }
    pub async fn send(&mut self, frame: Frame) -> io::Result<()> {
        if let Frame::Ingest { batch } = &frame {
            if !batch.schema_is_supported(self.ingest_ceiling) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "LIVE batch exceeds the subscription schema",
                ));
            }
        }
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

// Keep the framed handshake independent of the process's concrete stdio handles.
async fn accept_request(
    id: &str,
    input: &mut (impl AsyncRead + Unpin),
    output: &mut (impl AsyncWrite + Unpin),
) -> io::Result<Request> {
    api::frame::write(
        output,
        &Frame::Hello {
            id: id.into(),
            protocol: api::frame::PROTOCOL,
        },
    )
    .await?;
    api::frame::read(input).await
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
        let result = match validated_subscription(request) {
            Ok((stream, channel)) => {
                tokio::select! {
                    biased;
                    () = Self::closed() => return Ok(()),
                    result = handle(&mut self, stream, channel) => result,
                }
            }
            Err(error) => Err(error),
        };
        match result {
            Ok(()) => Ok(()),
            Err(error) => self.send(Frame::Failure { error }).await,
        }
    }
}

fn validated_subscription(request: Request) -> Result<(String, String), api::ProviderError> {
    match request {
        Request::Subscribe { stream, channel } | Request::SubscribeV2 { stream, channel }
            if valid_stream(&stream)
                && !channel.is_empty()
                && channel.len() <= 256
                && channel.trim() == channel
                && !channel.chars().any(char::is_control) =>
        {
            Ok((stream, channel))
        }
        _ => Err(api::ProviderError::Task(
            "expected a valid subscription".into(),
        )),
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
    #[tokio::test]
    async fn handshake_writes_hello_before_reading_request() {
        use tokio::io::{duplex, split};
        use tokio::time::{timeout, Duration};

        let (host, guest) = duplex(64);
        let (mut guest_input, mut guest_output) = split(guest);
        let (mut host_input, mut host_output) = split(host);
        let exchange = async {
            let (request, ()) = tokio::join!(
                accept_request("fixture", &mut guest_input, &mut guest_output),
                async {
                    assert!(matches!(
                        api::frame::read(&mut host_input).await.unwrap(),
                        Frame::Hello { id, protocol }
                            if id == "fixture" && protocol == api::frame::PROTOCOL
                    ));
                    api::frame::write(
                        &mut host_output,
                        &Request::Subscribe {
                            stream: "../invalid".into(),
                            channel: "demo-channel".into(),
                        },
                    )
                    .await
                    .unwrap();
                },
            );
            assert!(matches!(
                validated_subscription(request.unwrap()),
                Err(api::ProviderError::Task(message)) if message == "expected a valid subscription"
            ));
        };
        timeout(Duration::from_secs(2), exchange).await.unwrap();
    }

    #[tokio::test]
    async fn handshake_returns_eof_if_host_closes_before_sending_request() {
        use tokio::io::{duplex, split};
        use tokio::time::{timeout, Duration};

        let (host, guest) = duplex(64);
        let (mut guest_input, mut guest_output) = split(guest);
        let exchange = async {
            let (request, ()) = tokio::join!(
                accept_request("fixture", &mut guest_input, &mut guest_output),
                async {
                    let mut host = host;
                    assert!(matches!(
                        api::frame::read(&mut host).await.unwrap(),
                        Frame::Hello { .. }
                    ));
                    drop(host);
                },
            );
            assert!(matches!(request, Err(error) if error.kind() == io::ErrorKind::UnexpectedEof));
        };
        timeout(Duration::from_secs(2), exchange).await.unwrap();
    }

    #[test]
    fn subscription_checks_channel_byte_boundaries() {
        let subscription = |channel: String| Request::Subscribe {
            stream: "room-1.test_2".into(),
            channel,
        };
        assert!(validated_subscription(subscription("é".repeat(128))).is_ok());
        for channel in [
            String::new(),
            " trimmed".into(),
            "embedded\ncontrol".into(),
            "é".repeat(129),
        ] {
            assert!(validated_subscription(subscription(channel)).is_err());
        }
    }

    #[test]
    fn stream_ids_follow_the_host_contract() {
        assert!(valid_stream("room-1.test_2"));
        assert!(!valid_stream(""));
        assert!(!valid_stream("room\n"));
        assert!(!valid_stream(&"a".repeat(api::live::MAX_STREAM_CHARS + 1)));
    }
}
