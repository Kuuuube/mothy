pub mod snippets;
pub mod udev;
pub mod github_eval;
mod helpers;

#[must_use]
pub fn commands() -> Vec<crate::Command> {
    {
        udev::commands()
            .into_iter()
            .chain(snippets::commands())
            .chain(github_eval::commands())
            .collect()
    }
}
