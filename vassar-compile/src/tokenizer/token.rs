// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Token abstraction for the Vassar compiler.

use super::{Motif, TokenClass};

#[derive(Clone, Debug)]
pub struct Token {
    /// Token class.
    class: TokenClass,

    /// Token value.
    value: String,
}

impl Token {
    pub fn from(class: TokenClass, value: String) -> Self {
        Self {
            class,
            value,
        }
    }
}
