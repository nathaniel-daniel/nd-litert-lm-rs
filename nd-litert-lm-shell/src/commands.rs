use super::AppContext;
use super::CommandParser;
use crate::util::get_app_paths;
use crate::util::read_input_yn;
use anyhow::Context;
use anyhow::bail;

pub type CommandFunc =
    for<'a> fn(&'a mut AppContext, &'a mut CommandParser<'a>) -> anyhow::Result<CommandAction>;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum CommandAction {
    Continue,
    Exit,
    Restart,
}

pub fn bye(
    _context: &mut AppContext,
    _command_parser: &mut CommandParser,
) -> anyhow::Result<CommandAction> {
    Ok(CommandAction::Exit)
}

pub fn attach(
    context: &mut AppContext,
    command_parser: &mut CommandParser,
) -> anyhow::Result<CommandAction> {
    let path = command_parser.next_arg()?.context(".attach needs a path")?;
    let extension = path
        .rsplit_once('.')
        .map(|(_head, tail)| tail)
        .with_context(|| format!("Path \"{path}\" is missing an extension"))?
        .to_lowercase();

    match extension.as_str() {
        "jpg" | "jpeg" | "png" => {
            if context.image_attachment.is_some() {
                bail!("An image is already attached");
            }

            let data = std::fs::read(path).with_context(|| format!("Failed to read \"{path}\""))?;
            context.image_attachment = Some(data);

            println!("Attached \"{path}\" as an image.");
        }
        // TODO: Add support for OGG by converting to WAV.
        "mp3" | "wav" => {
            if context.image_attachment.is_some() {
                bail!("Audio is already attached");
            }

            let data = std::fs::read(path).with_context(|| format!("Failed to read \"{path}\""))?;
            context.audio_attachment = Some(data);

            println!("Attached \"{path}\" as audio.");
        }
        extension => {
            bail!("Unknown extension \"{extension}\"");
        }
    }

    Ok(CommandAction::Continue)
}

pub fn config(
    _context: &mut AppContext,
    command_parser: &mut CommandParser,
) -> anyhow::Result<CommandAction> {
    let arg = command_parser.next_arg()?;
    match arg {
        Some("edit") | None => {
            let app_paths = get_app_paths()?;
            let config = app_paths.data_dir.join("config.toml");
            opener::open(config)?;

            println!("Changes require a restart.");
            println!("Restart? [Y/N]");
            let yes = read_input_yn()?;
            if yes {
                return Ok(CommandAction::Restart);
            }

            Ok(CommandAction::Continue)
        }
        Some(arg) => {
            bail!("Unknown arg \"{arg}\"");
        }
    }
}

pub fn help(
    _context: &mut AppContext,
    _parser: &mut CommandParser,
) -> anyhow::Result<CommandAction> {
    let command_info = [
        (
            ".attach <path>",
            "Attach an image or audio to the next chat.",
        ),
        (".bye", "Exit the program."),
        (".config", "Open the config."),
        (".exit", "Exit the program."),
        (".help", "Get help about various commands."),
        (".thinking", "Show the current thinking settings."),
        (".thinking hide", "Hide thought process from the user."),
        (".thinking show", "Show thought process to the user."),
        (".quit", "Exit the program."),
    ];

    println!("Help");
    for (name, desc) in command_info {
        println!("{name}: {desc}");
    }

    Ok(CommandAction::Continue)
}

pub fn thinking(
    context: &mut AppContext,
    parser: &mut CommandParser,
) -> anyhow::Result<CommandAction> {
    let arg = parser.next_arg()?;
    match arg {
        Some("show") => {
            context.show_thinking = true;
            println!("Thinking will be shown.");
        }
        Some("hide") => {
            context.show_thinking = false;
            println!("Thinking will be hidden.");
        }
        Some(arg) => {
            bail!("Unknown subcommand \"{arg}\"");
        }
        None => {
            println!("Enable Thinking: {}", context.enable_thinking);
            println!("Show Thinking: {}", context.show_thinking);
        }
    }

    Ok(CommandAction::Continue)
}
