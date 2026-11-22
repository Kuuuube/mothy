pub mod github_eval;
mod helpers;
pub mod snippets;
pub mod udev;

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
