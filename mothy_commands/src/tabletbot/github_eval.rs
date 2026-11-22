use mothy_core::{error::Error, structs::Context};
use serenity::model::channel::Message;

use crate::tabletbot::helpers::{code, issues};


#[poise::command(context_menu_command = "Github Eval", guild_only)]
pub async fn github_eval(
    ctx: Context<'_>,
    #[description = "Message to eval"] msg: Message,
) -> Result<(), Error> {
    let _ = code::message(&ctx, &msg).await;
    let _ = issues::message(&ctx, &msg).await;
    Ok(())
}

#[must_use]
pub fn commands() -> [crate::Command; 1] {
    [github_eval()]
}
