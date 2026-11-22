use mothy_core::{
    error::Error,
    structs::{Context, Snippet},
};
use serenity::{
    builder::{AutocompleteChoice, CreateAutocompleteResponse, CreateEmbed},
    model::Colour,
};

// A shade of purple.
const ACCENT_COLOUR: Colour = Colour(0x8957e5);
const ERROR_COLOUR: Colour = Colour(0xe74c3c);

#[allow(clippy::unused_async)]
async fn autocomplete_snippet<'a>(
    ctx: Context<'_>,
    partial: &'a str,
) -> CreateAutocompleteResponse<'a> {
    let snippet_list: Vec<_> = ctx
        .data()
        .tabletbot_data
        .tabletbot_snippets
        .iter()
        .map(format_output)
        .filter(|name| name.to_lowercase().contains(&partial.to_lowercase()))
        .map(AutocompleteChoice::from)
        .take(25) // max of 25 autocomplete choices an be presented
        .collect();

    CreateAutocompleteResponse::new().set_choices(snippet_list)
}

/// Show a snippet
///
/// Allows usage of both just the id and the formatted name (id: title)
#[poise::command(slash_command, prefix_command, guild_only, track_edits)]
pub async fn snippet(
    ctx: Context<'_>,
    #[rest]
    #[description = "The snippet's id"]
    #[autocomplete = "autocomplete_snippet"]
    id: String,
) -> Result<(), Error> {
    // Lazily get snippet because this is a prefix command too.
    if let Some(snippet) = get_snippet_lazy(&ctx, &id) {
        let embed = embed(snippet);

        respond_embed(&ctx, embed, false).await;
    } else {
        respond_err(
            &ctx,
            "Failed to find snippet",
            &format!("Failed to find the snippet '{id}'"),
        )
        .await;
    }

    Ok(())
}

// Matches the snippet by checking if its starts with the id and name.
fn get_snippet_lazy(ctx: &Context<'_>, id: &str) -> Option<Snippet> {
    let data = ctx.data();

    data.tabletbot_data
        .tabletbot_snippets
        .iter()
        .find(|s| format_output(s).starts_with(id))
        .cloned()
}

fn embed<'a>(snippet: Snippet) -> CreateEmbed<'a> {
    CreateEmbed::default()
        .title(snippet.title)
        .description(snippet.content)
        .colour(ACCENT_COLOUR)
        .clone()
}

pub fn format_output(snippet: &Snippet) -> String {
    format!("{}: {}", snippet.id, snippet.title)
}

async fn respond_embed(ctx: &Context<'_>, embed: CreateEmbed<'_>, ephemeral: bool) {
    let builder = poise::CreateReply::default()
        .embed(embed)
        .ephemeral(ephemeral);
    let result = ctx.send(builder).await;

    if let Err(e) = result {
        println!("Failed to respond: {e}");
    }
}

async fn respond_err(ctx: &Context<'_>, title: &str, content: &str) {
    let embed = CreateEmbed::default()
        .title(title)
        .description(content)
        .colour(ERROR_COLOUR);

    respond_embed(ctx, embed, false).await;
}

#[must_use]
pub fn commands() -> [crate::Command; 1] {
    [snippet()]
}
