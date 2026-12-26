//! Provider-neutral contracts for live platform plugins.
//!
//! Provider plugins own transport, authentication, reconnects and parsing.
//! They never write points, feed rows or automation authority directly: they
//! emit these bounded ingestion messages and the host validates, stamps and
//! distributes the resulting canonical events.

#![forbid(unsafe_code)]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::Digest;

/// Original ingest schema. Its wire shape and legacy subscription stay stable.
pub const SCHEMA_VERSION: u32 = 1;
/// The eleven opt-in payload and capability additions.
pub const EXTENDED_SCHEMA_VERSION: u32 = 2;
/// Plugin-owned transport event consumed by the host ingestion boundary.
/// It is deliberately outside the reserved `live.` namespace; only plugins
/// with the `live.ingest` capability have it interpreted as ingestion.
pub const INGEST_EVENT_TYPE: &str = "platform.live.ingest";
pub const MAX_BATCH_MESSAGES: usize = 96;
pub const MAX_STREAM_CHARS: usize = 64;
pub const MAX_EVENT_TYPE_CHARS: usize = 32;

mod capabilities;
pub use capabilities::{extended_manifest, Capabilities};

pub mod payload;
use payload::{
    BannerData, ControlData, EmoteChatData, EnvelopeData, GoalUpdateData, LinkMicData,
    QuestionData, RoomNoticeData, RoomPinData, SocialData,
};

/// Provider channel identity supplied by a plugin. The host adds the trusted
/// platform owner before storing or publishing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChannelInput {
    pub id: String,
    pub handle: String,
    #[serde(default)]
    pub room_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChannelIdentity {
    pub platform: String,
    pub id: String,
    pub handle: String,
    pub room_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewerInput {
    pub id: String,
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ViewerIdentity {
    pub platform: String,
    pub id: String,
    pub handle: String,
    pub display_name: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

impl ViewerIdentity {
    pub fn key(&self) -> String {
        identity_key(&self.platform, &self.id)
    }
}

/// Collision-free storage/automation identity. The readable length-prefixed
/// form is used when it fits the existing 128-character viewer-key limit;
/// longer provider/plugin identities use stable SHA-256 fingerprints so they
/// can never collide by truncation.
pub fn identity_key(platform: &str, id: &str) -> String {
    let readable = format!("{}:{}:{}", platform, id.len(), id);
    if readable.len() <= 128 {
        return readable;
    }
    let platform_digest = sha256_hex(platform.as_bytes());
    let id_digest = sha256_hex(id.as_bytes());
    format!("p:{}:{}", &platform_digest[..16], &id_digest[..32])
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha2::Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum SessionState {
    Connecting,
    Connected,
    Reconnecting,
    Disconnected,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlatformError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum LivePayload {
    Chat {
        comment: String,
    },
    Follow,
    Subscription {
        #[serde(default)]
        tier: Option<String>,
        #[serde(default)]
        months: Option<u64>,
        #[serde(default)]
        gifted: bool,
    },
    Gift {
        id: String,
        name: String,
        count: u64,
        unit: String,
        amount: String,
    },
    Like {
        count: u64,
        #[serde(default)]
        total: Option<u64>,
    },
    Share {
        #[serde(default = "one")]
        count: u64,
    },
    Join,
    RoomStats {
        viewers: u64,
        #[serde(default)]
        total_users: Option<u64>,
    },
    Connected,
    Disconnected,
    EmoteChat {
        data: EmoteChatData,
    },
    Repost {
        data: SocialData,
    },
    Social {
        data: SocialData,
    },
    Envelope {
        data: Box<EnvelopeData>,
    },
    Control {
        data: ControlData,
    },
    Question {
        data: QuestionData,
    },
    RoomPin {
        data: RoomPinData,
    },
    RoomNotice {
        data: Box<RoomNoticeData>,
    },
    Banner {
        data: BannerData,
    },
    GoalUpdate {
        data: Box<GoalUpdateData>,
    },
    LinkMic {
        data: Box<LinkMicData>,
    },
}

fn one() -> u64 {
    1
}

// One exhaustive list keeps topic aliases, payload versions and session caps
// consistent. Catalog membership never grants platform authority.
macro_rules! live_topics {
    ($($variant:pat => ($native:literal, $active:literal, $version:ident $(, $capability:ident)?)),+ $(,)?) => {
        const TOPICS: &[(&str, &str)] = &[$(($native, $active)),+];

        impl LivePayload {
            pub fn event_type(&self) -> &'static str {
                match self { $($variant => $active),+ }
            }

            pub fn schema_version(&self) -> u32 {
                match self { $($variant => $version),+ }
            }

            pub fn permitted_by(&self, capabilities: &Capabilities) -> bool {
                match self { $($variant => true $(&& capabilities.$capability)?),+ }
            }
        }
    };
}

live_topics! {
    LivePayload::Chat { .. } => ("tiktok.chat", "live.chat", SCHEMA_VERSION, chat),
    LivePayload::Follow => ("tiktok.follow", "live.follow", SCHEMA_VERSION, follows),
    LivePayload::Subscription { .. } => ("tiktok.subscribe", "live.subscription", SCHEMA_VERSION, subscriptions),
    LivePayload::Gift { .. } => ("tiktok.gift", "live.gift", SCHEMA_VERSION, gifts),
    LivePayload::Like { .. } => ("tiktok.like", "live.like", SCHEMA_VERSION, likes),
    LivePayload::Share { .. } => ("tiktok.share", "live.share", SCHEMA_VERSION, shares),
    LivePayload::Join => ("tiktok.join", "live.join", SCHEMA_VERSION, joins),
    LivePayload::RoomStats { .. } => ("tiktok.room_stats", "live.room_stats", SCHEMA_VERSION, room_stats),
    LivePayload::Connected => ("tiktok.connected", "live.connected", SCHEMA_VERSION),
    LivePayload::Disconnected => ("tiktok.disconnected", "live.disconnected", SCHEMA_VERSION),
    LivePayload::EmoteChat { .. } => ("tiktok.emote_chat", "live.emote_chat", EXTENDED_SCHEMA_VERSION, emote_chat),
    LivePayload::Repost { .. } => ("tiktok.repost", "live.repost", EXTENDED_SCHEMA_VERSION, reposts),
    LivePayload::Social { .. } => ("tiktok.social", "live.social", EXTENDED_SCHEMA_VERSION, social),
    LivePayload::Envelope { .. } => ("tiktok.envelope", "live.envelope", EXTENDED_SCHEMA_VERSION, envelopes),
    LivePayload::Control { .. } => ("tiktok.control", "live.control", EXTENDED_SCHEMA_VERSION, control),
    LivePayload::Question { .. } => ("tiktok.question", "live.question", EXTENDED_SCHEMA_VERSION, questions),
    LivePayload::RoomPin { .. } => ("tiktok.room_pin", "live.room_pin", EXTENDED_SCHEMA_VERSION, room_pins),
    LivePayload::RoomNotice { .. } => ("tiktok.room_notice", "live.room_notice", EXTENDED_SCHEMA_VERSION, room_notices),
    LivePayload::Banner { .. } => ("tiktok.banner", "live.banner", EXTENDED_SCHEMA_VERSION, banners),
    LivePayload::GoalUpdate { .. } => ("tiktok.goal_update", "live.goal_update", EXTENDED_SCHEMA_VERSION, goal_updates),
    LivePayload::LinkMic { .. } => ("tiktok.link_mic", "live.link_mic", EXTENDED_SCHEMA_VERSION, link_mic),
}

pub fn is_live_trigger(topic: &str) -> bool {
    TOPICS.iter().any(|&(_, active)| active == topic)
}

/// Project a legacy name only when a corresponding typed payload exists.
/// This does not establish origin or grant native permissions.
pub fn canonical_trigger(topic: &str) -> Option<&'static str> {
    TOPICS
        .iter()
        .find_map(|&(native, active)| (native == topic).then_some(active))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LiveEventInput {
    #[serde(default)]
    pub source_event_id: Option<String>,
    #[serde(default)]
    pub occurred_at: Option<u64>,
    #[serde(default)]
    pub is_history: bool,
    #[serde(default)]
    pub user: Option<ViewerInput>,
    pub payload: LivePayload,
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LiveEnvelope {
    pub schema_version: u32,
    pub platform: String,
    pub connection_id: String,
    pub session_id: String,
    pub channel: ChannelIdentity,
    #[serde(default)]
    pub source_event_id: Option<String>,
    pub occurred_at: u64,
    pub received_at: u64,
    pub is_history: bool,
    #[serde(default)]
    pub user: Option<ViewerIdentity>,
    pub payload: LivePayload,
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub extensions: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSessionSnapshot {
    pub session_id: String,
    pub connection_id: String,
    pub platform: String,
    pub stream: String,
    pub state: SessionState,
    /// True when the host has retired this session, including terminal errors.
    #[serde(default)]
    pub ended: bool,
    #[serde(default)]
    pub channel: Option<ChannelIdentity>,
    pub capabilities: Capabilities,
    pub reconnect_attempt: u32,
    #[serde(default)]
    pub retry_after_ms: Option<u64>,
    #[serde(default)]
    pub error: Option<PlatformError>,
    pub started_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum PlatformIngestMessage {
    SessionStart {
        stream: String,
        channel: ChannelInput,
        #[serde(default)]
        capabilities: Capabilities,
    },
    SessionState {
        stream: String,
        state: SessionState,
        #[serde(default)]
        reconnect_attempt: u32,
        #[serde(default)]
        retry_after_ms: Option<u64>,
        #[serde(default)]
        error: Option<PlatformError>,
    },
    SessionEnd {
        stream: String,
        #[serde(default)]
        error: Option<PlatformError>,
    },
    Gap {
        stream: String,
        lost: u64,
    },
    Event {
        stream: String,
        // Boxed: LiveEventInput dominates the enum size (clippy
        // large_enum_variant as event types grow). Serde transparency
        // keeps the wire format unchanged.
        event: Box<LiveEventInput>,
    },
}

impl PlatformIngestMessage {
    fn schema_version(&self) -> u32 {
        match self {
            Self::SessionStart { capabilities, .. } => capabilities.schema_version(),
            Self::Event { event, .. } => event.payload.schema_version(),
            _ => SCHEMA_VERSION,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LiveIngestBatch {
    pub schema_version: u32,
    pub messages: Vec<PlatformIngestMessage>,
}

impl LiveIngestBatch {
    pub fn new(messages: Vec<PlatformIngestMessage>) -> Self {
        Self {
            schema_version: messages
                .iter()
                .map(PlatformIngestMessage::schema_version)
                .max()
                .unwrap_or(SCHEMA_VERSION),
            messages,
        }
    }

    /// Reject unknown versions and payloads newer than the declared batch or
    /// the ceiling the host selected for this subscription.
    pub fn schema_is_supported(&self, ceiling: u32) -> bool {
        matches!(
            self.schema_version,
            SCHEMA_VERSION | EXTENDED_SCHEMA_VERSION
        ) && self.schema_version <= ceiling
            && self
                .messages
                .iter()
                .all(|message| message.schema_version() <= self.schema_version)
    }
}

pub fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_keys_are_collision_free_and_bounded() {
        assert_eq!(identity_key("twitch", "42"), "twitch:2:42");
        let long = identity_key(&"platform".repeat(30), &"user".repeat(80));
        assert!(long.len() <= 128);
        assert!(long.starts_with("p:"));
        assert_ne!(identity_key("a:1:x", "bc"), identity_key("a", "1:xbc"));
    }

    #[test]
    fn batch_uses_versioned_wire_shape() {
        let batch = LiveIngestBatch::new(vec![PlatformIngestMessage::Gap {
            stream: "main".into(),
            lost: 2,
        }]);
        let value = serde_json::to_value(&batch).unwrap();
        assert_eq!(value["schemaVersion"], 1);
        assert_eq!(value["messages"][0]["kind"], "gap");
        let decoded: LiveIngestBatch = serde_json::from_value(value).unwrap();
        assert_eq!(decoded, batch);
    }

    #[test]
    fn legacy_aliases_are_one_way() {
        assert_eq!(canonical_trigger("tiktok.chat"), Some("live.chat"));
        let subscription = LivePayload::Subscription {
            tier: None,
            months: Some(2),
            gifted: false,
        };
        assert_eq!(
            canonical_trigger("tiktok.subscribe"),
            Some(subscription.event_type())
        );
        assert_eq!(canonical_trigger("tiktok.question"), Some("live.question"));
        assert!(is_live_trigger("live.question"));
        assert!(!is_live_trigger("live.subscribe"));
        let mut destinations = std::collections::BTreeSet::new();
        for &(native, active) in TOPICS {
            assert!(destinations.insert(active));
            assert_eq!(canonical_trigger(native), Some(active));
            assert_eq!(canonical_trigger(active), None);
            assert!(is_live_trigger(active));
            assert!(!is_live_trigger(native));
        }
    }
}
