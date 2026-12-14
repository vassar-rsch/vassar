// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Outgoing token buffer abstraction.

use super::{Charstream, Token, TokenClass, TokenizerState};

#[derive(Debug)]
/// Lazy tokenstream, converting a charstream to tokens as they are
/// required by the parser downstream.
pub struct Tokenstream {
    /// Outgoing token buffer.
    tokens: Vec<Token>,

    /// Incoming charstream.
    charstream: Charstream,

    /// Index.
    index: usize,
}

impl Tokenstream {
    /// Construct a new tokenstream from a tokenstream.
    pub fn from_charstream(charstream: Charstream) -> Self {
        Self {
            tokens: Vec::new(),
            charstream,
            index: 0,
        }
    }

    /// Construct the next token from the charstream, appending
    /// it to the outgoing token buffer and notifying the caller
    /// if a new token was constructed.
    pub fn tokenize(&mut self) -> Option<()> {
        let maybe_token = construct_next_token(&mut self.charstream);

        if let Some(t) = maybe_token {
            self.tokens.push(t);
            Some(())
        } else {
            None
        }
    }

    /// Peek `n` tokens ahead in the tokenstream without
    /// consuming any token.
    pub fn peek_by(&mut self, n: usize) -> Option<Token> {
        if self.index < self.tokens.len() {
            Some(self.tokens[self.index + n].clone())
        } else {
            // Lazy evaluation logic: while there are still
            // tokens to construct, keep constructing tokens
            // until we're ready to peek
            while let Some(_) = self.tokenize() {
                if self.tokens.len() > self.index + n {
                    return Some(self.tokens[self.index + n].clone());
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

/// Construct the next token from a charstream.
///
/// This function runs on a simple "finite state machine" model.
/// See documentation for `vassar_compile::TokenizerState` for more
/// information.
fn construct_next_token(charstream: &mut Charstream) -> Option<Token> {
    let mut state = TokenizerState::Await;
    let mut token_buffer = String::new();

    while let Some(c) = charstream.peek()
        && state != TokenizerState::Invalid
    {
        // Discard whitespace
        use TokenizerState::*;
        if state == Await {
            token_buffer.clear();
        }

        // FSM logic
        use TokenClass::*;
        match state {
            Await => match c {
                'a'..='z' => state = Construct(Identifier),
                '0'..='9' => state = Construct(Integer),
                '[' => state = Construct(OpenBracket),
                ']' => state = Construct(CloseBracket),
                '{' => state = Construct(OpenBrace),
                '}' => state = Construct(CloseBrace),
                '(' => state = Construct(OpenParen),
                ')' => state = Construct(CloseParen),
                ';' => state = Construct(Semicolon),
                ',' => state = Construct(Comma),
                '<' => state = Construct(Gets),
                '!' => state = Construct(Comment),
                ' ' | '\n' | '\t' => state = Await,
                _ => state = Invalid,
            },
            Construct(class) => match (class, c) {
                (Identifier, 'a'..='z' | '0'..='9' | '_') => (),
                (Integer, '0'..='9') => (),
                (Integer, '.') => state = Construct(Float),
                (Float, '0'..='9') => (),
                (Gets, '-') => (),
                (Comment, '\n') => state = Emit(class),
                (Comment, _) => (),
                _ => state = Emit(class),
            },
            Emit(class) => return Some(Token::from(class, token_buffer.to_owned())),
            Invalid => break,
        }

        // If we're emitting, `c` belongs to the *next* token
        if let Emit(_) = state {
            // do nothing
        } else {
            token_buffer.push(c);
            charstream.next();
        }
    }

    use TokenizerState::*;
    match state {
        Await => None,
        Construct(class) => Some(Token::from(class, token_buffer.to_owned())),
        Emit(class) => Some(Token::from(class, token_buffer.to_owned())),
        Invalid => todo!(),
    }
}
