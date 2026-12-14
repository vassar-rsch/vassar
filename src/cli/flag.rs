// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Command-line interface flags.

/// Command-line interface flags.
pub enum CliFlag {
    /// Input file.
    InputFile (Option<String>),    

    /// Output file.
    OutputFile (Option<String>),
}

impl TryFrom<String> for CliFlag {
    type Error = String;

    fn try_from(string: String) -> Result<Self, Self::Error> {
        use CliFlag::*;
        match string.as_str() {
            "--input" | "-i" => Ok(InputFile(None)),
            "--output" | "-o" => Ok(OutputFile(None)),
            _ => Err("unrecognized flag".to_string()),
        }
    }
}
