//! MoreChatHistory for Horizon: raises the chat history cap from vanilla's
//! 100 entries to 16384, for the display queue, the send queue and the
//! recent-chat list.
//!
//! Exact 1:1 Rust port of MoreChatHistory by JackFred (CC0-1.0,
//! https://github.com/JackFred2/MoreChatHistory). Upstream is one mixin:
//! `ChatComponentMixin.morechathistory_changeMaxHistory` is a
//! `@ModifyExpressionValue` over the `intValue=100` constant in the chat
//! component's three capped call sites, returning `original + 16284`. This
//! port maps that class code-for-code in `history`; the engine's chat
//! component enforces the cap inline, so the application of the cap waits on
//! a Horizon mod API surface (see the gap section in `horizon-mod.toml`).

pub mod history;

pub use history::{
    add_message_to_display_queue, add_message_to_queue, add_recent_chat,
    morechathistory_change_max_history, EXPANDED_MAX_HISTORY, VANILLA_MAX_HISTORY,
};

/// The mod. Upstream carries no config: the mixin's single expression value
/// has no settings surface, so the impl registers nothing and the history
/// cap lives in `history`.
#[derive(Default)]
pub struct MoreChatHistory;

#[mod_api::horizon_mod]
impl mod_api::Hooks for MoreChatHistory {
    fn register(&self, _r: &mut dyn mod_api::Registrar, _cx: &mod_api::RegistrationContext) {}
}
