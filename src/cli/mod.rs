// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Command-line interface for the Vassar program.

mod command;
mod flag;
mod parser;
mod state;

pub use command::CliCommand;
pub use flag::CliFlag;
pub use parser::CliParser;
use state::CliState;
