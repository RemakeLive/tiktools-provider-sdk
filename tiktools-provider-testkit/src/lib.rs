//! Exercise a provider executable over the public LIVE process protocol.
#![forbid(unsafe_code)]

use std::io;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tiktools_provider_api::frame::{self, Frame, Request};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};

/// A provider started with the same single-request, framed standard I/O
/// exchange used by TikTools. Dropping this value terminates the child.
pub struct ProviderProbe {
    child: Child,
    stdout: ChildStdout,
    timeout: Duration,
}

impl ProviderProbe {
    /// Start an executable, verify its Hello, and send the request. Use a
    /// generous timeout for providers that initialize real dependencies.
    pub async fn start(
        executable: &Path,
        expected_id: &str,
        request: Request,
        timeout: Duration,
    ) -> io::Result<Self> {
        let mut child = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn()?;
        let stdin = child.stdin.as_mut().expect("piped stdin");
        let mut stdout = child.stdout.take().expect("piped stdout");
        bounded(timeout, async {
            match frame::read::<Frame>(&mut stdout).await? {
                Frame::Hello {
                    id,
                    protocol: frame::PROTOCOL,
                } if id == expected_id => {}
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "unexpected provider Hello",
                    ))
                }
            }
            frame::write(stdin, &request).await
        })
        .await?;
        Ok(Self {
            child,
            stdout,
            timeout,
        })
    }

    pub async fn next_frame(&mut self) -> io::Result<Frame> {
        bounded(self.timeout, frame::read(&mut self.stdout)).await
    }

    /// Require a clean exit with no trailing output after the expected
    /// frames. This catches accidental logging or additional messages on stdout.
    pub async fn finish(mut self) -> io::Result<()> {
        drop(self.child.stdin.take());
        bounded(self.timeout, async {
            let mut extra = [0; 1];
            if self.stdout.read(&mut extra).await? != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unexpected trailing provider output",
                ));
            }
            let status = self.child.wait().await?;
            if !status.success() {
                return Err(io::Error::other(format!("provider exited with {status}")));
            }
            Ok(())
        })
        .await
    }
}

async fn bounded<T>(
    duration: Duration,
    future: impl std::future::Future<Output = io::Result<T>>,
) -> io::Result<T> {
    tokio::time::timeout(duration, future).await.map_err(|_| {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "provider protocol exchange timed out",
        )
    })?
}

/// Fictional observations for exercising every extended LIVE payload.
pub fn extended_live_payloads() -> Vec<tiktools_provider_api::live::LivePayload> {
    serde_json::from_str(include_str!("extended-live-fixture.json"))
        .expect("extended LIVE fixtures must match the SDK payload schema")
}
