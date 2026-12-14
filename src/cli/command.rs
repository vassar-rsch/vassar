// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Command-line interface commands.

/// Command-line interface commands.
pub enum CliCommand {

}

impl TryFrom<String> for CliCommand {
    type Error = String;

    fn try_from(string: String) -> Result<Self, Self::Error> {
        use CliCommand::*;
        match string.as_str() {
            _ => Err("unrecognized command".to_string()),
        }
    }
}
