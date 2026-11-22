pub mod fun;
pub mod management;
pub mod meta;
pub mod moths;
pub mod tabletbot;
pub mod utility;

use std::collections::HashSet;

use mothy_core::structs::CommandData;
pub use mothy_core::{
    error::Error,
    structs::{Command, Context, Data},
};

use lazy_static::lazy_static;

#[must_use]
pub fn commands() -> Vec<crate::Command> {
    let mut commands: Vec<crate::Command> = meta::commands()
        .into_iter()
        .chain(fun::commands())
        .chain(utility::commands())
        .chain(moths::commands())
        .chain(management::commands())
        .chain(tabletbot::commands())
        .collect();

    if std::env::var("DEV_COMMANDS")
        .map(|e| e.parse::<bool>())
        .is_ok_and(Result::unwrap_or_default)
    {
        for command in &mut commands {
            command.name = std::borrow::Cow::Owned(format!("dev{}", command.name));
        }
    }

    commands
}

pub async fn try_strip_prefix<'a>(
    ctx: &serenity::all::Context,
    msg: &'a serenity::all::Message,
) -> Result<Option<(&'a str, &'a str)>, Error> {
    let stock_prefix = "m";

    let Some(guild_id) = msg.guild_id else {
        if msg.content.strip_prefix(stock_prefix).is_some() {
            return Ok(Some(msg.content.split_at(stock_prefix.len())));
        } else {
            return Ok(None);
        }
    };

    let data = ctx.data_ref::<Data>();

    if let Some(prefix) = data
        .database
        .guild_handler
        .get(guild_id)
        .await
        .expect("TODO: anyhow to error?")
        .prefix
        && msg.content.strip_prefix(prefix.as_str()).is_some()
    {
        return Ok(Some(msg.content.split_at(prefix.len())));
    };

    if msg.content.strip_prefix(stock_prefix).is_some() {
        return Ok(Some(msg.content.split_at(stock_prefix.len())));
    }

    Ok(None)
}

pub fn init_data() -> CommandData {
    CommandData {
        urban_link_finder_regex: regex::Regex::new(r"\[(?<word>.*?)\]").unwrap(),
        urban_link_replacement: r"[$word](https://www.urbandictionary.com/define.php?term=$word)"
            .to_string(),
    }
}

// https://url.spec.whatwg.org/#component-percent-encode-set
pub fn utf8_url_encode(input: &str) -> String {
    // https://url.spec.whatwg.org/#percent-encode-set
    const C0_CONTROL_SET: [u8; 32] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
        0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D,
        0x1E, 0x1F,
    ];
    const QUERY_SET_ADDITIONS: [u8; 5] = [0x20, 0x22, 0x23, 0x3C, 0x3E];
    const PATH_SET_ADDITIONS: [u8; 5] = [0x3F, 0x5E, 0x60, 0x7B, 0x7D];
    const USERINFO_SET_ADDITIONS: [u8; 9] = [0x2F, 0x3A, 0x3B, 0x3D, 0x40, 0x5B, 0x5C, 0x5D, 0x7C];
    const COMPONENT_SET_ADDITIONS: [u8; 5] = [0x24, 0x25, 0x26, 0x2B, 0x2C];

    lazy_static! {
        static ref COMPONENT_SET_FULL: HashSet<u8> = C0_CONTROL_SET
            .into_iter()
            .chain(QUERY_SET_ADDITIONS)
            .chain(PATH_SET_ADDITIONS)
            .chain(USERINFO_SET_ADDITIONS)
            .chain(COMPONENT_SET_ADDITIONS)
            .collect();
    }

    const MINIMUM_CODEPOINT: u8 = 0x7E;

    let mut output = String::new();
    for byte in input.bytes() {
        if byte > MINIMUM_CODEPOINT || COMPONENT_SET_FULL.contains(&byte) {
            output += &format!("%{:X}", byte);
        } else {
            output.push(byte as char);
        }
    }
    output
}

#[test]
fn test_uri_component_encoder() {
    // https://url.spec.whatwg.org/#example-percent-encode-operations
    assert!(utf8_url_encode(" ") == "%20".to_string());
    assert!(utf8_url_encode("≡") == "%E2%89%A1".to_string());
    assert!(utf8_url_encode("‽") == "%E2%80%BD".to_string());
    assert!(utf8_url_encode("Say what‽") == "Say%20what%E2%80%BD".to_string());
}
