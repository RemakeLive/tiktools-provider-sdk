use crate::{EXTENDED_SCHEMA_VERSION, SCHEMA_VERSION};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

fn disabled(value: &bool) -> bool {
    !value
}

// Keep the manifest names, session flags and negotiated version in sync.
macro_rules! capabilities {
    ($($old:ident => $old_name:literal),+; $($new:ident => $new_name:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct Capabilities {
            $(#[serde(default)] pub $old: bool,)+
            // A provider rebuilt with the new SDK must keep writing a v1
            // SessionStart accepted by old hosts when these flags are off.
            $(#[serde(default, skip_serializing_if = "disabled")] pub $new: bool,)+
        }

        impl Capabilities {
            pub fn within_manifest(&self, allowed: &[String]) -> bool {
                let has = |name: &str| allowed.iter().any(|value| value == name);
                true $(&& (!self.$old || has($old_name)))+
                     $(&& (!self.$new || has($new_name)))+
            }

            pub fn schema_version(&self) -> u32 {
                if false $(|| self.$new)+ {
                    EXTENDED_SCHEMA_VERSION
                } else {
                    SCHEMA_VERSION
                }
            }
        }

        /// A manifest advertising a new kind opts into extended subscriptions.
        pub fn extended_manifest(allowed: &[String]) -> bool {
            allowed.iter().any(|name| matches!(name.as_str(), $($new_name)|+))
        }
    };
}

capabilities! {
    chat => "live.chat",
    follows => "live.follows",
    subscriptions => "live.subscriptions",
    gifts => "live.gifts",
    likes => "live.likes",
    shares => "live.shares",
    joins => "live.joins",
    room_stats => "live.roomStats",
    discovery => "live.discovery",
    send_chat => "live.sendChat",
    moderation => "live.moderation";
    emote_chat => "live.emoteChat",
    reposts => "live.reposts",
    social => "live.social",
    envelopes => "live.envelopes",
    control => "live.control",
    questions => "live.questions",
    room_pins => "live.roomPins",
    room_notices => "live.roomNotices",
    banners => "live.banners",
    goal_updates => "live.goalUpdates",
    link_mic => "live.linkMic",
}
