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

    /// Construct the next token from the charstream, appending
    /// it to the outgoing token buffer and notifying the caller
    /// if a new token was constructed.
    pub fn tokenize(&mut self) -> Option<()> {
        todo!()
    }

    /// Peek `n` tokens ahead in the tokenstream without
    /// consuming any token.
    pub fn peek_by(&mut self, n: usize) -> Option<Token> {
        if self.index < self.tokens.len() {
            Some (self.tokens[self.index + n].clone())
        } else {
            // Lazy evaluation logic: while there are still
            // tokens to construct, keep constructing tokens
            // until we're ready to peek
            while let Some(_) = self.tokenize() {
                if self.tokens.len() > self.index + n {
                    return Some (self.tokens[self.index + n].clone())
                }
            }

            None
        }
    }

    /// Peek at the next token in the tokenstream without
    /// consuming that token.
    pub fn peek(&mut self) -> Option<Token> {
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
