//! Observed fields shared by provider and native LIVE producers.
//! The envelope supplies message identity and history metadata. Participant
//! input is projected to host-stamped identities by the consumer.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "ChatAutomationEmote")]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmoteChatData {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emotes: Vec<LiveEmote>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SocialData {
    pub action: i64,
    pub follow_count: u64,
    pub share_count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnvelopeData {
    pub envelope_id: String,
    pub envelope_idc: String,
    pub business_type: i32,
    pub display: i32,
    pub diamond_count: u64,
    pub people_count: u64,
    pub unpack_at: i32,
    pub send_user_name: String,
    pub send_user_id: String,
    pub send_user_avatar_url: Option<String>,
    pub create_at: String,
    pub room_id: String,
    pub follow_show_status: i32,
    pub skin_id: i32,
    pub vote_count: u64,
    pub super_fan_count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlData {
    pub action: i32,
    /// The observed lifecycle classification in the producer's vocabulary.
    pub kind: String,
    pub tips: String,
    pub float_text: String,
    pub float_style: i32,
    pub perception_audience_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QuestionData {
    pub question_id: i64,
    pub content: String,
    pub answer_status: i32,
    pub create_time: i64,
    pub create_from: i32,
    pub answer_from: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoomPinData {
    pub action: i32,
    pub pinned_method: String,
    pub pin_time: i64,
    pub display_duration: i64,
    pub pin_msg_id: i64,
    pub ec_streamer_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoomNoticeData {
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
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BannerData {
    pub display_text: String,
    pub describe: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "GoalSubGoalAutomationData")]
pub struct GoalSubGoalData {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "GoalPinInfoAutomationData")]
pub struct GoalPinInfo {
    pub pin: bool,
    pub unpin: bool,
    pub pin_end_time: i64,
    pub sub_goal_id: i64,
    pub sub_goal_id_str: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GoalUpdateData {
    pub contributor_id: i64,
    pub contributor_id_str: String,
    pub contributor_display_id: String,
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
    pub contribute_subgoal: Option<GoalSubGoalData>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sub_goals: Vec<GoalSubGoalData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin_info: Option<GoalPinInfo>,
    pub stats_total_coins: u64,
    pub stats_total_contributor: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[serde(bound(deserialize = "User: Deserialize<'de>"))]
pub struct LinkMicData<User = super::ViewerInput> {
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
    pub linked_users: Vec<User>,
}
