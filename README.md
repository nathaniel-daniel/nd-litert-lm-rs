# nd-litert-lm-rs

A small Rust binding for [LiteRT-LM](https://github.com/google-ai-edge/LiteRT-LM).

## Issues

- The thinking config in a `LiteRtLmConversationOptionalArgs` is only applied the first message. Effectively, the thinking setting can only be set on the first message.
