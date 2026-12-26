//! Messages are UTF-8 JSON prefixed by a big-endian u32 length. A process
//! handles one query or stream. The host owns its lifetime and generation.
use crate::{
    discovery::{DiscoveryFailure, LiveRoom},
    ClientEvent, ConnectRequest, ConnectionInfo, ProviderError,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    io::{self, ErrorKind, Write},
    time::Duration,
};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const PROTOCOL: u32 = 1;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
// Serde JSON starts with 128 recursion slots and rejects when entry consumes
// the last slot. This bound applies to the whole frame, including the envelope.
const MAX_JSON_DEPTH: usize = 127;

/// Total budget for receiving the first Connected frame after Connect or Pick.
/// Three 60s attempts, the 30s and 60s waits, their positive jitter and the
/// hello handshake all fit, with room for the other startup steps.
pub const CONNECT_STARTUP_DEADLINE: Duration = Duration::from_secs(360);

// Never derive Debug for requests containing credentials.
#[derive(Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Connect {
        request: ConnectRequest,
    },
    Pick {
        session_cookie: String,
    },
    Browse {
        session_cookie: String,
        keyword: String,
        offset: usize,
    },
    Lookup {
        creator: String,
    },
    Subscribe {
        stream: String,
        channel: String,
    },
    /// Only sent to manifests that advertise an extended LIVE capability.
    /// The protocol framing and original Subscribe request remain unchanged.
    SubscribeV2 {
        stream: String,
        channel: String,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Frame {
    Hello {
        id: String,
        protocol: u32,
    },
    Connected {
        info: ConnectionInfo,
        verified_creator: Option<String>,
        streakable: Vec<String>,
    },
    Event {
        event: Box<ClientEvent>,
    },
    /// The native event source skipped messages but is still usable.
    Gap {
        lost: u64,
    },
    Rooms {
        result: Result<Vec<LiveRoom>, DiscoveryFailure>,
    },
    Room {
        room_id: Option<String>,
    },
    Ingest {
        batch: crate::live::LiveIngestBatch,
    },
    Failure {
        error: ProviderError,
    },
}

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid LIVE provider frame")
}

// Ignored fields in serde can be parsed on a different path. Check the
// structural depth before deserializing a receiver's chosen frame type.
fn check_json_depth(bytes: &[u8], mut depth: usize) -> io::Result<()> {
    let mut in_string = false;
    let mut escape = false;
    for byte in bytes {
        if in_string {
            if escape {
                escape = false;
            } else {
                match byte {
                    b'\\' => escape = true,
                    b'"' => in_string = false,
                    _ => (),
                }
            }
        } else {
            match byte {
                b'"' => in_string = true,
                b'[' | b'{' => {
                    depth += 1;
                    if depth > MAX_JSON_DEPTH {
                        return Err(invalid());
                    }
                }
                b']' | b'}' => depth = depth.checked_sub(1).ok_or_else(invalid)?,
                _ => (),
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct FrameFormatter {
    depth: usize,
}

impl FrameFormatter {
    fn open<W: Write + ?Sized>(&mut self, writer: &mut W, byte: u8) -> io::Result<()> {
        if self.depth == MAX_JSON_DEPTH {
            return Err(invalid());
        }
        self.depth += 1;
        writer.write_all(&[byte])
    }

    fn close<W: Write + ?Sized>(&mut self, writer: &mut W, byte: u8) -> io::Result<()> {
        self.depth -= 1;
        writer.write_all(&[byte])
    }
}

// Limit recursive encoding itself, rather than filling a buffer and only then
// discovering the sender produced a frame the receiver cannot deserialize.
impl serde_json::ser::Formatter for FrameFormatter {
    fn begin_array<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.open(writer, b'[')
    }

    fn end_array<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.close(writer, b']')
    }

    fn begin_object<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.open(writer, b'{')
    }

    fn end_object<W: Write + ?Sized>(&mut self, writer: &mut W) -> io::Result<()> {
        self.close(writer, b'}')
    }

    fn write_raw_fragment<W: Write + ?Sized>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        check_json_depth(fragment.as_bytes(), self.depth)?;
        writer.write_all(fragment.as_bytes())
    }
}

pub async fn read<T: DeserializeOwned>(input: &mut (impl AsyncRead + Unpin)) -> io::Result<T> {
    let len = input.read_u32().await? as usize;
    if !(1..=MAX_BYTES).contains(&len) {
        return Err(invalid());
    }
    let mut buf = vec![0; len];
    input.read_exact(&mut buf).await?;
    check_json_depth(&buf, 0)?;
    serde_json::from_slice(&buf).map_err(|_| invalid())
}

pub async fn write<T: Serialize>(out: &mut (impl AsyncWrite + Unpin), value: &T) -> io::Result<()> {
    let mut buf = Vec::new();
    value
        .serialize(&mut serde_json::Serializer::with_formatter(
            &mut buf,
            FrameFormatter::default(),
        ))
        .map_err(|_| invalid())?;
    if buf.len() > MAX_BYTES {
        return Err(invalid());
    }
    out.write_u32(buf.len() as u32).await?;
    out.write_all(&buf).await?;
    out.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn rejects_bad_lengths_and_truncation_before_parsing() {
        for bytes in [&[0, 0, 0, 0][..], &[255; 4], &[0, 0, 0, 3, b'{']] {
            assert!(read::<Frame>(&mut &bytes[..]).await.is_err());
        }
    }

    fn nested_extension(depth: usize) -> Frame {
        let mut data = serde_json::json!({
            "quote": r#"a backslash \ and a quote " do not add depth {{[["#
        });
        for _ in 0..depth {
            data = serde_json::Value::Array(vec![data]);
        }
        Frame::Event {
            event: Box::new(ClientEvent::Event(crate::events::ProviderEvent {
                base: crate::events::CanonicalLiveEvent::Extension { data },
                metadata: crate::events::EventMetadata {
                    method: "demo".into(),
                    msg_id: 1,
                    is_history: false,
                },
                gift: None,
            })),
        }
    }

    #[tokio::test]
    async fn sender_matches_receiver_depth_including_the_frame_envelope() {
        let json_depth_rejected = (0..MAX_JSON_DEPTH)
            .find(|depth| {
                let serialized = serde_json::to_vec(&nested_extension(*depth)).unwrap();
                serde_json::from_slice::<Frame>(&serialized).is_err()
            })
            .expect("frame wrapper contributes to the JSON depth");

        let mut good = Vec::new();
        write(&mut good, &nested_extension(json_depth_rejected - 1))
            .await
            .unwrap();
        assert!(matches!(
            read::<Frame>(&mut good.as_slice()).await,
            Ok(Frame::Event { .. })
        ));

        let deep = nested_extension(json_depth_rejected);
        let mut rejected = Vec::new();
        assert!(write(&mut rejected, &deep).await.is_err());
        assert!(rejected.is_empty());

        // The receiver also rejects a peer which supplies the deep frame
        // directly, independent of what it would otherwise deserialize.
        let serialized = serde_json::to_vec(&deep).unwrap();
        let mut raw = (serialized.len() as u32).to_be_bytes().to_vec();
        raw.extend(serialized);
        assert!(read::<serde::de::IgnoredAny>(&mut raw.as_slice())
            .await
            .is_err());
    }

    #[tokio::test]
    async fn multiple_frames_keep_boundaries() {
        let mut wire = vec![];
        for n in 0..2 {
            write(
                &mut wire,
                &Frame::Hello {
                    id: n.to_string(),
                    protocol: PROTOCOL,
                },
            )
            .await
            .unwrap();
        }
        let mut input = wire.as_slice();
        for n in 0..2 {
            assert!(
                matches!(read::<Frame>(&mut input).await.unwrap(),Frame::Hello{id,protocol:PROTOCOL} if id==n.to_string())
            );
        }
        assert!(input.is_empty());
    }
}
