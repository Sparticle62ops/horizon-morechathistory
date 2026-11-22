//! `ChatComponentMixin` (red.jackf.morechathistory.mixins, CC0-1.0), ported
//! 1:1. One `@ModifyExpressionValue` over the `intValue=100` constant:
//!
//! ```java
//! @ModifyExpressionValue(
//!         method = {"addMessageToDisplayQueue", "addMessageToQueue", "addRecentChat"},
//!         at = @At(value = "CONSTANT", args = "intValue=100"))
//! public int morechathistory_changeMaxHistory(int original) {
//!     return original + 16284;
//! }
//! ```
//!
//! The three `ChatComponent` call sites the mixin targets are mirrored here
//! with vanilla's trim behavior so the cap's effect is tested: the display
//! queue (`addMessageToDisplayQueue`) and the send queue
//! (`addMessageToQueue`) truncate the oldest entries past the cap, and
//! `addRecentChat` drops the oldest recent-chat entry before pushing.

/// The constant the mixin modifies, vanilla's `intValue=100`.
pub const VANILLA_MAX_HISTORY: i32 = 100;

/// The mixin's added value: `original + 16284` takes the cap to 16384.
pub const MIXIN_ADDED: i32 = 16284;

/// `ChatComponentMixin.morechathistory_changeMaxHistory`, exact 1:1.
pub fn morechathistory_change_max_history(original: i32) -> i32 {
    original + MIXIN_ADDED
}

/// The cap the three call sites enforce after the mixin's modification.
pub const EXPANDED_MAX_HISTORY: usize = 16384;

/// `ChatComponent.addMessageToDisplayQueue` / `addMessageToQueue`: push and
/// trim the queue to the (modified) cap, dropping from the oldest side the
/// way the backing deque does.
pub fn add_message_to_display_queue(history: &mut Vec<String>, message: String) {
    history.push(message);
    if history.len() as i32 > morechathistory_change_max_history(VANILLA_MAX_HISTORY) {
        let overflow =
            history.len() as i32 - morechathistory_change_max_history(VANILLA_MAX_HISTORY);
        history.drain(..overflow as usize);
    }
}

/// `addMessageToQueue` shares the display queue's trim (same constant, same
/// modification).
pub fn add_message_to_queue(history: &mut Vec<String>, message: String) {
    add_message_to_display_queue(history, message)
}

/// `ChatComponent.addRecentChat`: a full recent-chat list drops its oldest
/// entry, then pushes.
pub fn add_recent_chat(recent: &mut Vec<String>, message: String) {
    if recent.last().map(String::as_str) != Some(message.as_str()) {
        if recent.len() >= morechathistory_change_max_history(VANILLA_MAX_HISTORY) as usize {
            recent.remove(0);
        }
        recent.push(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modified_constant_matches_upstream() {
        // 100 + 16284 = 16384, exactly upstream's expanded cap.
        assert_eq!(
            morechathistory_change_max_history(VANILLA_MAX_HISTORY),
            16384
        );
        assert_eq!(morechathistory_change_max_history(100), EXPANDED_MAX_HISTORY as i32);
        // Vanilla stays vanilla without the modification.
        assert_ne!(VANILLA_MAX_HISTORY, morechathistory_change_max_history(VANILLA_MAX_HISTORY));
    }

    #[test]
    fn display_queue_trims_to_the_expanded_cap() {
        let mut history: Vec<String> = (0..16_400).map(|i| format!("msg{i}")).collect();
        add_message_to_display_queue(&mut history, "msg16400".to_string());
        assert_eq!(history.len(), EXPANDED_MAX_HISTORY);
        assert_eq!(history.first(), Some(&"msg17".to_string()));
        assert_eq!(history.last(), Some(&"msg16400".to_string()));
    }

    #[test]
    fn send_queue_trims_the_same_way() {
        let mut queue: Vec<String> = (0..16_390).map(|i| format!("q{i}")).collect();
        add_message_to_queue(&mut queue, "qlast".to_string());
        assert_eq!(queue.len(), EXPANDED_MAX_HISTORY);
        assert_eq!(queue.last(), Some(&"qlast".to_string()));
    }

    #[test]
    fn recent_chat_drops_the_oldest_when_full() {
        let mut recent: Vec<String> = (0..16_384).map(|i| format!("r{i}")).collect();
        add_recent_chat(&mut recent, "rlast".to_string());
        assert_eq!(recent.len(), EXPANDED_MAX_HISTORY);
        assert_eq!(recent.first(), Some(&"r1".to_string()));
        assert_eq!(recent.last(), Some(&"rlast".to_string()));
    }

    #[test]
    fn recent_chat_keeps_a_repeated_last_message() {
        let mut recent = vec!["hi".to_string()];
        add_recent_chat(&mut recent, "hi".to_string());
        assert_eq!(recent, vec!["hi".to_string()]);
    }

    #[test]
    fn short_histories_are_untouched() {
        let mut history = vec!["hi".to_string()];
        add_message_to_display_queue(&mut history, "again".to_string());
        assert_eq!(history, vec!["hi".to_string(), "again".to_string()]);
    }
}
