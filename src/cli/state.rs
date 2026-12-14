// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Command-line interface state.

use super::CliFlag;

/// State of the command-line argument parser.
pub enum CliState {
    /// Binary invoked, awaiting a command.
    Invoke,

    /// Awaiting a flag.
    Await,

    /// Flag parsed, awaiting an argument.
    Flag (CliFlag),
}
