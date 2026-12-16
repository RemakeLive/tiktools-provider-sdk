//! Rich event projections for existing feed and automation consumers.
//! The wire fields form a versioned subset of the provider's normalized JSON.
//! Unprojected topics travel as opaque extensions.
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventUser {
    pub id: u64,
    pub nickname: String,
    pub unique_id: String,
    pub sec_uid: String,
    pub avatar_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_subscriber: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moderator: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveEmote {
    pub id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcode: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emote_type: Option<i32>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatEvent {
    pub user: EventUser,
    pub comment: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<LiveEmote>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmoteChatEvent {
    pub user: EventUser,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<LiveEmote>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftEvent {
    pub user: EventUser,
    pub gift_id: u64,
    pub gift_name: String,
    pub diamond_count: u64,
    pub repeat_count: u64,
    pub combo_count: u64,
    pub group_id: u64,
    pub repeat_end: bool,
    pub gift_image_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LikeEvent {
    pub user: EventUser,
    pub count: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberEvent {
    pub user: EventUser,
    pub member_count: u64,
    pub action: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialEvent {
    pub user: EventUser,
    pub action: i64,
    pub follow_count: u64,
    pub share_count: u64,
    pub share_type: i64,
    pub share_target: String,
    pub share_display_style: i64,
    pub follow_type: i32,
    pub scene: String,
    pub target_user_id: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomUserEvent {
    pub total: u64,
    pub popularity: u64,
    pub total_user: u64,
    pub anonymous: u64,
    pub top_viewers: Vec<TopViewer>,
    pub ranked_viewers: Vec<TopViewer>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopViewer {
    pub rank: u64,
    pub score: u64,
    pub delta: u64,
    pub user: EventUser,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscribeEvent {
    pub user: EventUser,
    pub sub_month: u64,
    pub subscribe_type: i32,
    pub old_subscribe_status: i32,
    pub subscribing_status: i32,
    pub exhibition_type: i32,
    pub message_type: i32,
    pub gift_source: i32,
    pub message_display_style: i32,
    pub is_send: bool,
    pub is_custom: bool,
    pub package_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeEvent {
    pub envelope_id: String,
    pub envelope_idc: String,
    pub business_type: i32,
    pub display: i32,
    pub diamond_count: u64,
    pub people_count: u64,
    pub unpack_at: i32,
    pub send_user_name: String,
    pub send_user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_user_avatar_url: Option<String>,
    pub create_at: String,
    pub room_id: String,
    pub follow_show_status: i32,
    pub skin_id: i32,
    pub vote_count: u64,
    pub super_fan_count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlEvent {
    pub action: i32,
    pub tips: String,
    pub float_text: String,
    pub float_style: i32,
    pub perception_audience_text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionEvent {
    pub user: EventUser,
    pub question_id: i64,
    pub content: String,
    pub answer_status: i32,
    pub create_time: i64,
    pub create_from: i32,
    pub answer_from: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomPinEvent {
    pub operator: EventUser,
    pub action: i32,
    pub pinned_method: String,
    pub pin_time: i64,
    pub display_duration: i64,
    pub pin_msg_id: i64,
    pub ec_streamer_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned: Option<Box<CanonicalLiveEvent>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomEvent {
    pub content: String,
    pub source: i32,
    pub scene: String,
    pub sub_scene: String,
    pub is_welcome: bool,
    pub support_landscape: bool,
    pub show_duration_ms: i64,
    pub schema: String,
    pub signature: String,
    pub signature_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BannerEvent {
    pub display_text: String,
    pub describe: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalSubGoal {
    pub subgoal_type: i32,
    pub id: i64,
    pub id_str: String,
    pub progress: u64,
    pub target: u64,
    pub gift_name: String,
    pub gift_diamond_count: u64,
    pub recommended_text: String,
    pub recommended_header: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalPinInfo {
    pub pin: bool,
    pub unpin: bool,
    pub pin_end_time: i64,
    pub sub_goal_id: i64,
    pub sub_goal_id_str: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalUpdateEvent {
    pub contributor_id: i64,
    pub contributor_id_str: String,
    pub contributor_display_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contributor_avatar_url: Option<String>,
    pub contribute_count: u64,
    pub contribute_score: u64,
    pub gift_repeat_count: u64,
    pub update_source: i32,
    pub goal_extra: String,
    pub goal_id: i64,
    pub goal_id_str: String,
    pub goal_type: i32,
    pub goal_status: i32,
    pub goal_description: String,
    pub indicator_key: String,
    pub indicator_op: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribute_subgoal: Option<GoalSubGoal>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_goals: Vec<GoalSubGoal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin_info: Option<GoalPinInfo>,
    pub stats_total_coins: u64,
    pub stats_total_contributor: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkMicEvent {
    pub message_type: i32,
    pub anchor_linkmic_id: i32,
    pub anchor_linkmic_id_str: String,
    pub user_id: i64,
    pub fan_ticket: u64,
    pub total_linkmic_fan_ticket: u64,
    pub channel_id: i64,
    pub layout: i32,
    pub vendor: i32,
    pub dimension: i32,
    pub theme: String,
    pub invite_uid: i64,
    pub answer: i32,
    pub start_time: i64,
    pub start_time_ms: i64,
    pub duration: i32,
    pub match_type: i32,
    pub win: bool,
    pub show_popup: bool,
    pub prompts: String,
    pub to_user_id: i64,
    pub linkmic_layout: i64,
    pub from_user_id: i64,
    pub tips: String,
    pub confluence_type: i32,
    pub from_room_id: i64,
    pub invite_type: i32,
    pub sub_type: i64,
    pub rival_anchor_id: i64,
    pub rival_linkmic_id: i32,
    pub rival_linkmic_id_str: String,
    pub sec_invite_uid: i64,
    pub scene: i64,
    pub sec_apply_uid: i64,
    pub sec_from_user_id: String,
    pub sec_to_user_id: String,
    pub reply_type: i32,
    pub reply_prompts: String,
    pub fan_ticket_icon_type: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_users: Vec<EventUser>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CanonicalLiveEvent {
    Chat(ChatEvent),
    EmoteChat(EmoteChatEvent),
    Gift(GiftEvent),
    Like(LikeEvent),
    Member(MemberEvent),
    Social(SocialEvent),
    RoomUser(RoomUserEvent),
    Subscribe(SubscribeEvent),
    Envelope(EnvelopeEvent),
    Control(ControlEvent),
    Question(QuestionEvent),
    RoomPin(RoomPinEvent),
    Room(RoomEvent),
    Banner(BannerEvent),
    GoalUpdate(GoalUpdateEvent),
    LinkMic(LinkMicEvent),
    Unknown { method: String, payload: Vec<u8> },
    Extension { data: serde_json::Value },
}
impl CanonicalLiveEvent {
    pub fn user(&self) -> Option<&EventUser> {
        match self {
            Self::Chat(event) => Some(&event.user),
            Self::EmoteChat(event) => Some(&event.user),
            Self::Gift(event) => Some(&event.user),
            Self::Like(event) => Some(&event.user),
            Self::Member(event) => Some(&event.user),
            Self::Social(event) => Some(&event.user),
            Self::Subscribe(event) => Some(&event.user),
            Self::Question(event) => Some(&event.user),
            Self::RoomPin(event) => Some(&event.operator),

            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialKind {
    Unknown,
    Follow,
    Share,
    Repost,
    Other,
}
pub fn classify_social_action(action: i64) -> SocialKind {
    match action {
        0 => SocialKind::Unknown,
        1 => SocialKind::Follow,
        3 => SocialKind::Share,
        4 => SocialKind::Repost,
        _ => SocialKind::Other,
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    Unknown,
    StreamPaused,
    StreamUnpaused,
    StreamEnded,
    StreamSuspended,
    Other,
}
pub fn classify_control_action(action: i32) -> ControlKind {
    match action {
        0 => ControlKind::Unknown,
        1 => ControlKind::StreamPaused,
        2 => ControlKind::StreamUnpaused,
        3 => ControlKind::StreamEnded,
        4 => ControlKind::StreamSuspended,
        _ => ControlKind::Other,
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventMetadata {
    pub method: String,
    pub msg_id: u64,
    pub is_history: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftEnrichment {
    pub name: String,
    pub diamond_count: u64,
    pub streakable: bool,
    pub icon_url: Option<String>,
}

/// One canonical normalized event plus TikTools-only enrichment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderEvent {
    pub base: CanonicalLiveEvent,
    pub metadata: EventMetadata,
    pub gift: Option<GiftEnrichment>,
}

impl ProviderEvent {
    pub fn user(&self) -> Option<&EventUser> {
        self.base.user()
    }

    pub fn method(&self) -> &str {
        &self.metadata.method
    }

    pub fn msg_id(&self) -> u64 {
        self.metadata.msg_id
    }

    pub fn is_history(&self) -> bool {
        self.metadata.is_history
    }

    pub fn gift_name(&self) -> Option<&str> {
        let CanonicalLiveEvent::Gift(event) = &self.base else {
            return None;
        };
        if !event.gift_name.is_empty() {
            return Some(event.gift_name.as_str());
        }
        self.gift
            .as_ref()
            .map(|gift| gift.name.as_str())
            .filter(|name| !name.is_empty())
            .or(Some("Gift"))
    }

    pub fn gift_diamond_count(&self) -> Option<u64> {
        let CanonicalLiveEvent::Gift(event) = &self.base else {
            return None;
        };
        Some(if event.diamond_count == 0 {
            self.gift
                .as_ref()
                .map(|gift| gift.diamond_count)
                .unwrap_or_default()
        } else {
            event.diamond_count
        })
    }

    pub fn gift_streakable(&self) -> bool {
        self.gift.as_ref().is_some_and(|gift| gift.streakable)
    }

    pub fn gift_icon_url(&self) -> Option<&str> {
        let event_image = match &self.base {
            CanonicalLiveEvent::Gift(event) => event.gift_image_url.as_deref(),
            _ => None,
        };
        event_image.filter(|url| safe_artwork(url)).or_else(|| {
            self.gift
                .as_ref()
                .and_then(|gift| gift.icon_url.as_deref())
                .filter(|url| safe_artwork(url))
        })
    }
}

fn safe_artwork(value: &str) -> bool {
    value.len() <= 2048
        && url::Url::parse(value).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some()
                && url.username().is_empty()
                && url.password().is_none()
        })
}
