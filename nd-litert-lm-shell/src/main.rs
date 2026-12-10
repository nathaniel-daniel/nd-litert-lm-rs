mod config;
mod tools;
mod util;

use self::config::Config;
use crate::util::get_app_paths;
use crate::util::get_file_name_from_url;
use crate::util::read_input;
use crate::util::read_input_yn;
use anyhow::Context;
use anyhow::bail;
use anyhow::ensure;
use nd_litert_lm::Backend;
use nd_litert_lm::Conversation;
use nd_litert_lm::ConversationConfig;
use nd_litert_lm::ConversationFunctionParameters;
use nd_litert_lm::ConversationMessage;
use nd_litert_lm::ConversationMessageContent;
use nd_litert_lm::ConversationMessageRole;
use nd_litert_lm::ConversationOptionalArgs;
use nd_litert_lm::ConversationTool;
use nd_litert_lm::ConversationToolProperty;
use nd_litert_lm::Engine;
use nd_litert_lm::EngineSettings;
use nd_litert_lm::LogSeverity;
use nd_litert_lm::ThinkingConfig;
use nd_litert_lm::get_api_version;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::Path;

// const MODEL_URL: &str = "https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm/resolve/main/gemma-4-E2B-it-gpu.litertlm?download=true";
const DEFAULT_MODEL_URL: &str = "https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm/resolve/main/gemma-4-E2B-it.litertlm?download=true";

fn download_to_path_cli(url: &str, path: impl AsRef<Path>) -> anyhow::Result<()> {
    let path = path.as_ref();

    let response = ureq::get(url).call()?;
    let body = response.into_body();
    let content_length = body
        .content_length()
        .context("Missing content length header")?;

    let progress_bar = indicatif::ProgressBar::new(content_length);
    let progress_bar_style_template = "[Time = {elapsed_precise} | ETA = {eta_precise} | Speed = {bytes_per_sec}] {wide_bar} {bytes}/{total_bytes}";
    let progress_bar_style = indicatif::ProgressStyle::default_bar()
        .template(progress_bar_style_template)
        .expect("Invalid progress bar style template");
    progress_bar.set_style(progress_bar_style);

    let reader = body.into_reader();
    let temp_path = path.with_added_extension("temp");
    let mut out_file = File::create(&temp_path)?;
    std::io::copy(&mut progress_bar.wrap_read(reader), &mut out_file)?;
    out_file.flush()?;
    out_file.sync_all()?;
    drop(out_file);
    std::fs::rename(temp_path, path)?;

    Ok(())
}

fn run_attach_command(
    command_parser: &mut CommandParser,
    image_attachment: &mut Option<Vec<u8>>,
    audio_attachment: &mut Option<Vec<u8>>,
) -> anyhow::Result<()> {
    if image_attachment.is_some() {
        bail!("An image is already attached");
    }

    let path = command_parser.next_arg()?.context(".attach needs a path")?;
    let extension = path
        .rsplit_once('.')
        .map(|(_head, tail)| tail)
        .with_context(|| format!("Path \"{path}\" is missing an extension"))?
        .to_lowercase();

    match extension.as_str() {
        "jpg" | "jpeg" | "png" => {
            let data = std::fs::read(path).with_context(|| format!("Failed to read \"{path}\""))?;
            *image_attachment = Some(data);

            println!("Attached \"{path}\" as an image.");
        }
        // TODO: Add support for OGG by converting to WAV.
        "mp3" | "wav" => {
            let data = std::fs::read(path).with_context(|| format!("Failed to read \"{path}\""))?;
            *audio_attachment = Some(data);

            println!("Attached \"{path}\" as audio.");
        }
        extension => {
            bail!("Unknown extension \"{extension}\"");
        }
    }

    Ok(())
}

fn run_config_command(command_parser: &mut CommandParser) -> anyhow::Result<bool> {
    let arg = command_parser.next_arg()?;
    match arg {
        Some("edit") | None => {
            let app_paths = get_app_paths()?;
            let config = app_paths.data_dir.join("config.toml");
            opener::open(config)?;

            println!("Changes require a restart.");
            println!("Restart? [Y/N]");
            let yes = read_input_yn()?;

            Ok(yes)
        }
        Some(arg) => {
            bail!("Unknown arg \"{arg}\"");
        }
    }
}

fn run_help_command() {
    let command_info = [
        (
            ".attach <path>",
            "Attach an image or audio to the next chat.",
        ),
        (".bye", "Exit the program."),
        (".config", "Open the config."),
        (".disable-thinking", "Disable thinking."),
        (".enable-thinking", "Enable thinking."),
        (".exit", "Exit the program."),
        (".help", "Get help about various commands."),
        (".hide-thinking", "Hide thought process from the user."),
        (".show-thinking", "Show thought process to the user."),
        (".quit", "Exit the program."),
    ];

    println!("Help");
    for (name, desc) in command_info {
        println!("{name}: {desc}");
    }
}

#[derive(Debug)]
struct CommandParser<'a> {
    text: &'a str,
}

impl<'a> CommandParser<'a> {
    fn new(text: &'a str) -> Self {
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

    fn next_command(&mut self) -> Option<&'a str> {
        self.text = self.text.trim();
        self.read_word()
    }

    fn next_arg(&mut self) -> anyhow::Result<Option<&'a str>> {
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

fn set_tools(conversation_config: &ConversationConfig) -> anyhow::Result<()> {
    conversation_config.set_tools(&[
        ConversationTool {
            name: "get_time".to_string(),
            description: "Get the current time.".to_string(),
            parameters: ConversationFunctionParameters {
                properties: HashMap::new(),
                required: Vec::new(),
            },
        },
        ConversationTool {
            name: "read_dir".to_string(),
            description: "Read a dir.".to_string(),
            parameters: ConversationFunctionParameters {
                properties: {
                    let mut map = HashMap::new();
                    map.insert(
                        "path".to_string(),
                        ConversationToolProperty::String { description: None },
                    );
                    map
                },
                required: Vec::new(),
            },
        },
        ConversationTool {
            name: "read_file".to_string(),
            description: "Read a text file.".to_string(),
            parameters: ConversationFunctionParameters {
                properties: {
                    let mut map = HashMap::new();
                    map.insert(
                        "path".to_string(),
                        ConversationToolProperty::String { description: None },
                    );
                    map
                },
                required: Vec::new(),
            },
        },
        ConversationTool {
            name: "pwd".to_string(),
            description: "Get the current dir.".to_string(),
            parameters: ConversationFunctionParameters {
                properties: {
                    let mut map = HashMap::new();
                    map.insert(
                        "path".to_string(),
                        ConversationToolProperty::String { description: None },
                    );
                    map
                },
                required: Vec::new(),
            },
        },
    ])?;

    Ok(())
}

fn main_loop() -> anyhow::Result<bool> {
    let config = Config::load()?;

    let api_version = get_api_version().context("Failed to get api version")?;
    println!("Lite-RT-LM Version: {api_version}");
    nd_litert_lm::set_min_log_level(LogSeverity::Silent)?;

    let model_url = config
        .engine
        .model_url
        .as_deref()
        .unwrap_or(DEFAULT_MODEL_URL);
    let app_paths = get_app_paths()?;
    let model_file_name = get_file_name_from_url(model_url)?;
    let model_path = app_paths.cache_dir.join(&model_file_name);
    if !model_path.try_exists()? {
        println!("Model \"{model_file_name}\" has not been downloaded yet.");
        println!("Download? [Y/N]");
        let yes = read_input_yn()?;
        if !yes {
            println!("Exiting...");
            return Ok(false);
        }

        download_to_path_cli(model_url, &model_path).context("Failed to download model")?;
    }

    println!("Enter system message (Press Enter to skip.):");
    let system_message = read_input()?;

    let backend = config
        .engine
        .backend
        .map(Backend::from)
        .unwrap_or(Backend::Cpu);
    let vision_backend = config
        .engine
        .vision_backend
        .map(Backend::from)
        .unwrap_or(Backend::Cpu);
    let audio_backend = config
        .engine
        .audio_backend
        .map(Backend::from)
        .unwrap_or(Backend::Cpu);
    let engine_settings = EngineSettings::new(
        &model_path,
        backend,
        Some(vision_backend),
        Some(audio_backend),
    )
    .context("Failed to create engine settings")?;
    engine_settings.set_max_num_tokens(32_768)?;
    match backend {
        Backend::Cpu => {
            // This setting only makes sense for CPUs.
            engine_settings.set_num_threads(4)?;
        }
        Backend::Gpu => {
            // I believe this only works for GPUs.
            let speculative_decoding = config.engine.speculative_decoding.unwrap_or(false);
            engine_settings.set_enable_speculative_decoding(speculative_decoding)?;
        }
        Backend::Npu => {}
    }

    let engine = Engine::new(&engine_settings).context("Failed to create engine")?;

    let conversation_config =
        ConversationConfig::new().context("Failed to create conversation config")?;
    if !system_message.trim().is_empty() {
        conversation_config.set_system_message(system_message.as_str())?;
        println!("System prompt set.");
    }
    set_tools(&conversation_config)?;
    let conversation = Conversation::new(&engine, &conversation_config)
        .context("Failed to create conversation")?;

    let thinking_config = ThinkingConfig::new().context("Failed to create thinking config")?;
    let enable_thinking = config.conversation.enable_thinking.unwrap_or(true);
    thinking_config.enable_thinking(enable_thinking)?;

    let conversation_optional_args = ConversationOptionalArgs::new()?;
    conversation_optional_args.set_thinking_config(&thinking_config)?;

    let mut show_thinking = config.conversation.show_thinking.unwrap_or(false);
    let mut image_attachment = None;
    let mut audio_attachment = None;
    run_help_command();
    loop {
        print!("> ");
        std::io::stdout().flush()?;
        let input = read_input()?;
        let mut command_parser = CommandParser::new(input.trim());
        let command_name = command_parser.next_command().unwrap_or("").to_lowercase();
        match command_name.as_str() {
            ".attach" => {
                match run_attach_command(
                    &mut command_parser,
                    &mut image_attachment,
                    &mut audio_attachment,
                ) {
                    Ok(()) => {}
                    Err(error) => {
                        println!("Error: {error:?}");
                    }
                }

                continue;
            }
            ".bye" | ".exit" | ".quit" => {
                break;
            }
            ".config" => match run_config_command(&mut command_parser) {
                Ok(should_restart) => {
                    if should_restart {
                        return Ok(true);
                    } else {
                        continue;
                    }
                }
                Err(error) => {
                    println!("Error: {error:?}");
                }
            },
            ".enable-thinking" => {
                thinking_config.enable_thinking(true)?;
                conversation_optional_args.set_thinking_config(&thinking_config)?;

                println!("Thinking enabled.");
                continue;
            }
            ".disable-thinking" => {
                thinking_config.enable_thinking(false)?;
                conversation_optional_args.set_thinking_config(&thinking_config)?;

                println!("Thinking disabled.");
                continue;
            }
            ".help" => {
                run_help_command();

                continue;
            }
            ".hide-thinking" => {
                show_thinking = false;

                println!("Thinking will be hidden.");
                continue;
            }
            ".show-thinking" => {
                show_thinking = true;

                println!("Thinking will be shown.");
                continue;
            }
            _ => {
                if command_name.starts_with('.') {
                    println!("Unknown command \"{command_name}\"");
                    continue;
                }
            }
        }

        let mut content = Vec::with_capacity(3);
        if let Some(image) = image_attachment.take() {
            content.push(ConversationMessageContent::Image {
                blob: Some(image),
                path: None,
            });
        }
        if let Some(audio) = audio_attachment.take() {
            content.push(ConversationMessageContent::Audio {
                blob: Some(audio),
                path: None,
            });
        }
        content.push(ConversationMessageContent::Text { text: input });

        let mut response = conversation
            .send_message(
                &ConversationMessage {
                    role: ConversationMessageRole::User,
                    content,
                    tool_calls: Vec::new(),
                    channels: HashMap::new(),
                },
                Some(&conversation_optional_args),
            )
            .context("Failed to send message")?;

        let parsed = loop {
            let parsed = response.get_string_parsed()?;
            if let Some(channel) = parsed.channels.get("thought")
                && show_thinking
            {
                println!("<< {channel}");
            }

            ensure!(parsed.content.is_empty() ^ parsed.tool_calls.is_empty());

            if !parsed.content.is_empty() {
                break parsed;
            }

            let mut tool_responses = Vec::with_capacity(parsed.tool_calls.len());
            for tool_call in parsed.tool_calls.iter() {
                let tool_name = tool_call.name.as_str();
                let response = match tool_name {
                    "get_time" => self::tools::get_time(),
                    "read_dir" => {
                        let path = tool_call
                            .arguments
                            .get("path")
                            .map(|path| path.as_str())
                            .unwrap_or(".");
                        self::tools::read_dir(path)?
                    }
                    "read_file" => {
                        let path = tool_call
                            .arguments
                            .get("path")
                            .map(|path| path.as_str())
                            .unwrap_or(".");
                        self::tools::read_file(path)?
                    }
                    "pwd" => self::tools::pwd()?,
                    _ => bail!("Unknown tool \"{tool_name}\""),
                };

                if show_thinking {
                    let response_json = serde_json::to_string(&response)?;

                    print!("<< {}", tool_call.name);
                    print!("(");
                    let num_args = tool_call.arguments.len();
                    for (i, (key, value)) in tool_call.arguments.iter().enumerate() {
                        print!("{key}={value:?}");
                        if i + 1 != num_args {
                            print!(", ");
                        }
                    }
                    print!(") = {response_json}");
                    println!();
                }

                tool_responses.push(ConversationMessageContent::ToolResponse {
                    name: tool_name.to_string(),
                    response,
                });
            }

            response = conversation
                .send_message(
                    &ConversationMessage {
                        role: ConversationMessageRole::Tool,
                        content: tool_responses,
                        tool_calls: Vec::new(),
                        channels: HashMap::new(),
                    },
                    Some(&conversation_optional_args),
                )
                .context("Failed to send message")?;
        };
        for content in parsed.content.iter() {
            match content {
                ConversationMessageContent::Text { text } => {
                    println!("< {text}");
                }
                ConversationMessageContent::Image { .. } => {
                    bail!("Model unexpectedly generated an image.");
                }
                ConversationMessageContent::Audio { .. } => {
                    bail!("Model unexpectedly generated audio.");
                }
                ConversationMessageContent::ToolResponse { .. } => {
                    bail!("Model unexpectedly generated a tool response.");
                }
            }
        }
    }
    println!("Exiting...");

    Ok(false)
}

fn main() -> anyhow::Result<()> {
    loop {
        let restart = main_loop()?;
        if !restart {
            break;
        }
    }

    Ok(())
}
