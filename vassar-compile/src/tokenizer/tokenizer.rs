// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Public tokenizer abstraction.

use super::{Charstream, Token, Tokenstream};

#[derive(Debug)]
/// Public tokenizer abstraction for the Vassar compiler.
pub struct Tokenizer {
    /// Lazy tokenstream.
    tokenstream: Tokenstream,
}

impl Tokenizer {
    /// Construct a new tokenizer from an input `String`.
    pub fn from(string: String) -> Self {
        Self {
            tokenstream: Tokenstream::from_charstream(
                Charstream::from_string(string),
            ),
        }
    }

    /// Peek `n` tokens ahead from this tokenizer without discarding
    /// any tokens.
    pub fn peek_by(&mut self, n: usize) -> Option<Token> {
        self.tokenstream.peek_by(n)
    }

    /// Peek at the next token from this tokenizer without discarding
    /// any tokens.
    pub fn peek(&mut self) -> Option<Token> {
        self.tokenstream.peek()
    }

    /// Discard the next `n` tokens.
    pub fn skip_by(&mut self, n: usize) {
        self.tokenstream.skip_by(n);
    }

    /// Get the next token from this tokenizer and discard it.
    pub fn next(&mut self) -> Option<Token> {
        self.tokenstream.next()
    }
}
