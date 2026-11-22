use octocrab::Octocrab;

use crate::structs::{Snippet, Tabletbot};

pub fn init(octocrab: Option<Octocrab>) -> Result<Tabletbot, Box<dyn std::error::Error>> {
    Ok(Tabletbot {
        tabletbot_snippets: snippets()?,
        octocrab,
    })
}

pub fn snippets() -> Result<Vec<Snippet>, Box<dyn std::error::Error>> {
    let snippets_json = include_str!("../../assets/tabletbot_snippets/snippets_combined.json");
    let snippets_data: Vec<Snippet> = serde_json::from_str(snippets_json)?;
    Ok(snippets_data)
}
