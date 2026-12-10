use super::AppContext;
use super::CommandParser;
use anyhow::bail;

pub fn thinking(context: &mut AppContext, parser: &mut CommandParser) -> anyhow::Result<()> {
    let arg = parser.next_arg()?;
    match arg {
        Some("enable" | "true") => {
            context.enable_thinking(true)?;
            println!("Thinking enabled.");
        }
        Some("disable" | "false") => {
            context.enable_thinking(false)?;
            println!("Thinking disabled.");
        }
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
