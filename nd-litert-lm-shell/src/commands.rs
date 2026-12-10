use super::AppContext;
use super::CommandParser;
use anyhow::bail;

pub fn help(_context: &mut AppContext, _parser: &mut CommandParser) -> anyhow::Result<()> {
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

    Ok(())
}

pub fn thinking(context: &mut AppContext, parser: &mut CommandParser) -> anyhow::Result<()> {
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

    Ok(())
}
