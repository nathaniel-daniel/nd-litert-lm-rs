use crate::Config;
use anyhow::Context;
use nd_litert_lm::ConversationOptionalArgs;
use nd_litert_lm::ThinkingConfig;

#[derive(Debug)]
pub struct CommandParser<'a> {
    text: &'a str,
}

impl<'a> CommandParser<'a> {
    pub fn new(text: &'a str) -> Self {
        let text = text.trim();
        Self { text }
    }

    fn advance(&mut self, n: usize) {
        self.text = &self.text[n..];
    }

    fn read_word(&mut self) -> Option<&'a str> {
        if self.text.is_empty() {
            return None;
        }

        let optional_arg = self.text.split_once(' ');
        let arg = match optional_arg {
            Some((head, tail)) => {
                self.text = tail;
                head
            }
            None => std::mem::take(&mut self.text),
        };

        Some(arg)
    }

    pub fn next_command(&mut self) -> Option<&'a str> {
        self.text = self.text.trim();
        self.read_word()
    }

    pub fn next_arg(&mut self) -> anyhow::Result<Option<&'a str>> {
        loop {
            self.text = self.text.trim();

            if self.text.is_empty() {
                return Ok(None);
            }

            if self.text.starts_with('"') {
                let mut end_index = None;

                for (index, ch) in self.text.char_indices().skip(1) {
                    if ch == '"' {
                        // Index should be non-inclusive for indexing.
                        end_index = Some(index + 1);
                        break;
                    }
                }
                let end_index = end_index.context("Unpaired \" in argument")?;
                let arg = &self.text[..end_index];
                self.advance(arg.len());

                return Ok(Some(&arg[1..end_index - 1]));
            }

            let arg = match self.read_word() {
                Some(arg) => arg,
                None => return Ok(None),
            };
            if !arg.is_empty() {
                return Ok(Some(arg));
            }
        }
    }
}

pub struct AppContext {
    pub conversation_optional_args: ConversationOptionalArgs,
    pub thinking_config: ThinkingConfig,

    pub show_thinking: bool,

    pub enable_thinking: bool,
}

impl AppContext {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let conversation_optional_args = ConversationOptionalArgs::new()?;
        let thinking_config = ThinkingConfig::new()?;

        let show_thinking = config.conversation.show_thinking.unwrap_or(false);

        let enable_thinking = config.conversation.enable_thinking.unwrap_or(true);
        thinking_config.enable_thinking(enable_thinking)?;
        conversation_optional_args.set_thinking_config(&thinking_config)?;

        Ok(AppContext {
            conversation_optional_args,
            show_thinking,

            enable_thinking,
            thinking_config,
        })
    }

    pub fn enable_thinking(&mut self, enabled: bool) -> anyhow::Result<()> {
        self.enable_thinking = enabled;
        self.thinking_config.enable_thinking(enabled)?;
        self.conversation_optional_args
            .set_thinking_config(&self.thinking_config)?;

        Ok(())
    }
}
