use crate::{Context, Error, utf8_url_encode};

use mothy_core::structs::CommandData;
use poise::serenity_prelude as serenity;

use reqwest::Client as ReqwestClient;
use serde::Deserialize;

#[derive(Deserialize)]
struct Respon {
    list: Vec<Definition>,
}

#[derive(Deserialize)]
struct Definition {
    #[allow(clippy::struct_field_names)]
    definition: String,
    example: String,
    word: String,
    permalink: String,
}

// TODO: Add option to switch to a different definition

/// Get the definition of a term on Urban Dictionary
#[poise::command(
    prefix_command,
    slash_command,
    category = "Utility",
    install_context = "Guild|User",
    interaction_context = "Guild|BotDm|PrivateChannel"
)]
pub async fn urban(
    ctx: Context<'_>,
    #[description = "Query to search the definition of"] term: String,
) -> Result<(), Error> {
    let command_data = &ctx.data().command_data;

    let reqwest = ReqwestClient::new();
    let response = reqwest
        .get("https://api.urbandictionary.com/v0/define")
        .query(&[("term", &term)])
        .send()
        .await?
        .json::<Respon>()
        .await?;
    if response.list.is_empty() {
        ctx.say(format!(
            "No definitions found for `{term}`. Try a different word."
        ))
        .await?;
        return Ok(());
    }

    let choice = &response.list[0];

    let embed = serenity::CreateEmbed::new()
        .title(&choice.word)
        .url(&choice.permalink)
        .description(format!(
            "**Definition:**\n{}\n\n **Example:**\n{}\n\n",
            inflate_links(command_data, &choice.definition),
            inflate_links(command_data, &choice.example)
        ));

    ctx.send(poise::CreateReply::new().embed(embed)).await?;

    Ok(())
}

pub fn inflate_links<'a>(command_data: &CommandData, text: &'a str) -> std::borrow::Cow<'a, str> {
    command_data
        .urban_link_finder_regex
        .replace_all(text, |caps: &regex::Captures| {
            let word = caps.name("word").unwrap().as_str();
            let encoded_word = utf8_url_encode(word);
            format!("[{word}](https://www.urbandictionary.com/define.php?term={encoded_word})")
        })
}

#[must_use]
pub fn commands() -> [crate::Command; 1] {
    [urban()]
}

#[test]
fn inflate_links_correctly() {
    let command_data = crate::init_data();
    assert!(
        inflate_links(&command_data, "Moth is [attracted] [to the] [Lämp]")
            == "Moth is [attracted](https://www.urbandictionary.com/define.php?term=attracted) [to the](https://www.urbandictionary.com/define.php?term=to%20the) [Lämp](https://www.urbandictionary.com/define.php?term=L%C3%A4mp)"
    );
}
