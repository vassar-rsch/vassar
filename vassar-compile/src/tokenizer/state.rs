// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Tokenizer machine states.

use super::TokenClass;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum TokenizerState {
    /// Token await.
    Await,

    /// Token construction.
    Construct (TokenClass),

    /// Token emission.
    Emit (TokenClass),

    /// Error.
    Invalid,
}
