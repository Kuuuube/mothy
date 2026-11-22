use std::{borrow::Cow, sync::OnceLock, time::Duration};

use ::serenity::{
    builder::CreateInteractionResponseMessage,
    model::{Colour, application::ComponentInteraction},
};
use mothy_core::{error::Error, structs::Context};
use octocrab::models::issues::Issue;
use poise::serenity_prelude::{
    self as serenity, ButtonStyle, CreateActionRow, CreateButton, CreateEmbed,
    CreateInteractionResponse, Message, Permissions,
};
use regex::Regex;
use to_arraystring::ToArrayString;

use crate::tabletbot::helpers::issues_utils::Embeddable;

const ERROR_COLOUR: Colour = Colour(0xe74c3c);

const DEFAULT_REPO_OWNER: &str = "OpenTabletDriver";
const DEFAULT_REPO_NAME: &str = "OpenTabletDriver";

enum Kind {
    Delete,
    HideBody,
}

impl Kind {
    fn from_id(id: &str, ctx_id: &str) -> Option<Self> {
        let this = match id.strip_prefix(ctx_id)? {
            "delete" => Self::Delete,
            "hide_body" => Self::HideBody,
            _ => return None,
        };

        Some(this)
    }
}

pub async fn message(ctx: &Context<'_>, message: &Message) -> Result<(), Error> {
    let issues = issues(message).await;

    let Some(issues) = issues else { return Ok(()) };

    let first_issue = issues.first();
    let embed = first_issue
        .map(|i| i.embed(true))
        .ok_or_else(|| Error::Custom("Github issues embed fail".into()))?;

    let ctx_id = message.id.get().to_arraystring();

    let remove_id = format!("{ctx_id}delete");
    let hide_body_id = format!("{ctx_id}hide_body");

    let remove = serenity::CreateComponent::ActionRow(CreateActionRow::Buttons(Cow::Owned(vec![
        CreateButton::new(&*remove_id)
            .label("delete")
            .style(ButtonStyle::Danger),
    ])));

    let components =
        serenity::CreateComponent::ActionRow(serenity::CreateActionRow::Buttons(Cow::Owned(vec![
            CreateButton::new(&*remove_id)
                .label("delete")
                .style(ButtonStyle::Danger),
            CreateButton::new(&*hide_body_id).label("hide body"),
        ])));

    let msg_result = ctx
        .send(
            poise::CreateReply::default()
                .embed(embed)
                .components(vec![components]),
        )
        .await;

    let mut msg_deleted = false;
    let mut body_hid = false;
    while let Some(press) = serenity::ComponentInteractionCollector::new(ctx.serenity_context())
        .filter(move |press| press.data.custom_id.starts_with(&*ctx_id))
        .timeout(Duration::from_mins(1))
        .await
    {
        let has_perms = press.member.as_ref().is_some_and(|member| {
            member
                .permissions
                .is_some_and(|member_perms| member_perms.contains(Permissions::MANAGE_MESSAGES))
        });

        // Users who do not own the message or have permissions cannot execute the interactions.
        if !(press.user.id == message.author.id || has_perms) {
            interaction_err(
                ctx,
                &press,
                "Unable to use interaction because you are missing `MANAGE_MESSAGES`.",
            )
            .await;

            continue;
        }

        match Kind::from_id(&press.data.custom_id, &ctx_id) {
            Some(Kind::Delete) => {
                let _ = press
                    .create_response(ctx.http(), CreateInteractionResponse::Acknowledge)
                    .await;
                if let Ok(ref msg) = msg_result {
                    let _ = msg.delete(*ctx).await;
                }
                msg_deleted = true;
            }
            Some(Kind::HideBody) => {
                if !body_hid {
                    let hid_body_embed = first_issue
                        .map(|i| i.embed(false))
                        .ok_or_else(|| Error::Custom("Github issues embed fail".into()))?;

                    let _ = press
                        .create_response(
                            ctx.http(),
                            serenity::CreateInteractionResponse::UpdateMessage(
                                serenity::CreateInteractionResponseMessage::new()
                                    .embed(hid_body_embed)
                                    .components(vec![remove.clone()]),
                            ),
                        )
                        .await;
                }
                body_hid = true;
            }
            None => {}
        }
    }

    // Triggers on timeout.
    if !msg_deleted && let Ok(msg) = msg_result {
        let _ = msg
            .edit(*ctx, poise::CreateReply::default().components(vec![]))
            .await;
    }
    Ok(())
}

const CUSTOM_REPOS: [RepositoryInfo; 4] = [
    RepositoryInfo {
        prefix: "tabletbot",
        repo_name: "TabletBot",
        owner: "OpenTabletDriver",
    },
    RepositoryInfo {
        prefix: "hidsharp",
        repo_name: "HIDSharpCore",
        owner: "OpenTabletDriver",
    },
    RepositoryInfo {
        prefix: "plugin",
        repo_name: "Plugin-Repository",
        owner: "OpenTabletDriver",
    },
    RepositoryInfo {
        prefix: "web",
        repo_name: "opentabletdriver.github.io",
        owner: "OpenTabletDriver",
    },
];

struct RepositoryInfo<'a> {
    pub prefix: &'a str,
    pub repo_name: &'a str,
    pub owner: &'a str,
}

async fn issues(message: &Message) -> Option<Vec<Issue>> {
    let mut collection = vec![];
    let client = octocrab::instance();
    let ratelimit = client.ratelimit();

    let regex = get_issue_regex();

    let issues = client.issues(DEFAULT_REPO_OWNER, DEFAULT_REPO_NAME);

    for capture in regex.captures_iter(&message.content) {
        let Some(m) = capture.get(2) else { continue };

        let issue_num = m.as_str().parse::<u64>().expect("Match is not a number");

        let ratelimit = ratelimit
            .get()
            .await
            .expect("Failed to get github rate limit");

        if let Some(repo) = capture.get(1) {
            let repository = CUSTOM_REPOS
                .iter()
                .find(|x| x.prefix == repo.as_str().to_lowercase());
            // if there is not a repository that matches the input, ignore.
            let Some(repository) = repository else {
                continue;
            };

            if let Ok(issue) = client
                .issues(repository.owner, repository.repo_name)
                .get(issue_num)
                .await
            {
                collection.push(issue);
                continue;
            }
        }

        if ratelimit.rate.remaining >= 1
            && let Ok(issue) = issues.get(issue_num).await
        {
            collection.push(issue);
        }
    }

    if collection.is_empty() {
        None
    } else {
        Some(collection)
    }
}

fn get_issue_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r" ?([a-zA-Z0-9-_.]+)?#([0-9]+)\b").unwrap())
}

pub async fn interaction_err(ctx: &Context<'_>, press: &ComponentInteraction, content: &str) {
    let builder = CreateInteractionResponse::Message(
        CreateInteractionResponseMessage::new()
            .embed(
                CreateEmbed::new()
                    .title("Unable to execute interaction")
                    .description(content)
                    .colour(ERROR_COLOUR),
            )
            .ephemeral(true),
    );
    let _ = press.create_response(ctx.http(), builder).await;
}
