// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Outgoing token buffer abstraction.

use super::{Charstream, Token};

#[derive(Debug)]
/// Lazy tokenizer, converting a charstream to tokens as they are
/// required by the parser downstream.
pub struct Tokenstream {
    /// Outgoing token buffer.
    tokens: Vec<Token>,

    /// Index.
    index: usize,
}

impl Tokenstream {
    /// Construct a new tokenstream from a tokenstream.
    pub fn new(charstream: Charstream) -> Self {
        Self {
            tokens: Vec::new(),
            index: 0,
        }
    }

    /// Peek `n` tokens ahead in the tokenstream without
    /// consuming any token.
    pub fn peek_by(&self, n: usize) -> Option<Token> {
        if self.index < self.tokens.len() {
            Some (self.tokens[self.index + n].clone())
        } else {
            None
        }
    }

    /// Peek at the next token in the tokenstream without
    /// consuming that token.
    pub fn peek(&self) -> Option<Token> {
        self.peek_by(0)
    }

    /// Return the next token in the tokenstream and
    /// consume it.
    pub fn next(&mut self) -> Option<Token> {
        let next = self.peek_by(0);
        self.index += 1;
        next        
    }

    /// Discard the next `n` characters in the tokenstream without
    /// returning them.
    pub fn skip_by(&mut self, n: usize) {
        self.index += n;
    }
}
