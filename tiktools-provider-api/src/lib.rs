//! Versioned LIVE sidecar protocol. No transport or platform dependencies.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;
pub use tiktools_live as live;
pub mod discovery;
pub mod events;
pub mod frame;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectRequest {
    pub unique_id: String,
    pub session_cookie: String,
    #[serde(default)]
    pub room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionInfo {
    pub unique_id: String,
    /// Native-only evidence that discovery tied this creator to this room.
    /// RPC/JSON input cannot supply this authority.
    #[serde(skip)]
    pub verified_creator: Option<String>,
    pub room_id: String,
    pub title: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
    pub viewers: u64,
    pub total_users: u64,
    pub gifts: Vec<GiftInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GiftInfo {
    pub id: String,
    pub name: String,
    pub diamond_count: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(skip)]
    pub streakable: bool,
}

#[derive(Debug, Error, Serialize, Deserialize)]
pub enum ProviderError {
    #[error("LIVE creator handle is empty")]
    InvalidCreator,
    #[error("LIVE session is empty and guest bootstrap did not provide an identity")]
    EmptySession,
    #[error("LIVE session expired or is no longer accepted; sign in again")]
    SessionExpired,
    #[error("LIVE requires interactive verification before this session can continue")]
    ChallengeRequired,
    #[error("LIVE creator is not live")]
    CreatorOffline,
    #[error("LIVE creator was not found")]
    CreatorNotFound,
    #[error("LIVE discovery failed: {0}")]
    Discovery(String),
    #[error("LIVE rate limit (HTTP 429); wait before reconnecting")]
    RateLimited { retry_after: Option<Duration> },
    #[error("LIVE temporary transport failure: {0}")]
    RetryableTransport(String),
    #[error("LIVE signing bundle failed: {0}")]
    Bundle(String),
    #[error("LIVE signer failed: {0}")]
    Signer(String),
    #[error("LIVE transport failed: {0}")]
    Transport(String),
    #[error("LIVE client task failed: {0}")]
    Task(String),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum ClientEvent {
    Connected(ConnectionInfo),
    Event(events::ProviderEvent),
    Reconnecting { attempt: u64, delay_ms: u64 },
    Disconnected { reason: String },
    Error { phase: ErrorPhase, message: String },
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPhase {
    Connect,
    Live,
}
