# MoreChatHistory (Horizon port)

A Rust port of [MoreChatHistory](https://github.com/JackFredMods/MoreChatHistory)
(JackFred, CC0-1.0) for Horizon. Raises the chat history cap from vanilla's
100 entries to 16384, for the display queue, the send queue and the
recent-chat list.

Upstream is a three-injection mixin: the chat component's backing deque is
created with capacity 16384, and the three history-limit constants read
16384 instead of 100. This port keeps that behavior exactly; nothing else
about the chat paths changes.

Credited to sparticle.
