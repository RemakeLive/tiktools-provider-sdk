//! Domain discovery values exposed by LIVE providers.

use serde::{Deserialize, Serialize};

/// A room returned by a live search endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LiveRoom {
    pub unique_id: String,
    pub room_id: String,
    pub nickname: String,
    pub title: String,
    pub viewers: u64,
}

/// Why a LIVE browse failed, at the granularity the control plane and the UI
/// need to react differently: sign in, slow down, retry, or give up.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum DiscoveryFailureKind {
    /// The provider requires a signed-in session for this request.
    AuthRequired,
    /// The provider asked the client to slow down.
    RateLimited,
    /// The request never completed (network failure or timeout).
    Transport,
    /// The provider answered, but with a shape we do not understand.
    InvalidResponse,
    /// The provider refused for another reason (region, finished room, ...).
    Refused,
    /// The host could not resolve or start the provider.
    HostUnavailable,
}

/// A classified LIVE browse failure. The message is safe to surface: it is
/// derived from a provider status and never carries the cookie header.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct DiscoveryFailure {
    pub kind: DiscoveryFailureKind,
    pub message: String,
}
