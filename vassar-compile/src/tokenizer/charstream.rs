// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Character stream abstraction.

#[derive(Debug)]
/// Incoming stream of characters to be tokenized.
pub struct Charstream {
    /// Incoming characters.
    characters: Vec<char>,

    /// Index.
    index: usize,
}

impl Charstream {
    /// Construct a new charstream from an input `String`.
    pub fn from_string(string: String) -> Self {
        Self {
            characters: string.chars().collect(),
            index: 0,
        }
    }

    /// Peek `n` characters ahead in the charstream without
    /// consuming any character.
    pub fn peek_by(&self, n: usize) -> Option<char> {
        if self.index < self.characters.len() {
            Some (self.characters[self.index + n])
        } else {
            None
        }
    }

    /// Peek at the next character in the charstream without
    /// consuming that character.
    pub fn peek(&self) -> Option<char> {
        self.peek_by(0)
    }

    /// Return the next character in the charstream and
    /// consume it.
    pub fn next(&mut self) -> Option<char> {
        let next = self.peek_by(0);
        self.index += 1;
        next        
    }

    /// Discard the next `n` characters in the charstream without
    /// returning them.
    pub fn skip_by(&mut self, n: usize) {
        self.index += n;
    }
}
