use crate::Config;
use anyhow::Context;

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
    pub enable_thinking: bool,
    pub show_thinking: bool,
    pub image_attachment: Option<Vec<u8>>,
    pub audio_attachment: Option<Vec<u8>>,
}

impl AppContext {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let enable_thinking = config.conversation.enable_thinking.unwrap_or(true);
        let show_thinking = config.conversation.show_thinking.unwrap_or(false);

        Ok(AppContext {
            enable_thinking,
            show_thinking,
            image_attachment: None,
            audio_attachment: None,
        })
    }
}
