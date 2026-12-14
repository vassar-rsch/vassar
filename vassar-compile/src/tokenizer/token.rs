// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Token abstraction for the Vassar compiler.

use super::TokenClass;

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Token {
    /// Token class.
    class: TokenClass,

    /// Token value.
    value: String,
}

impl Token {
    /// Construct a token from an input token class and a value.
    pub fn from(class: TokenClass, value: String) -> Self {
        Self { class, value }
    }

    /// Construct an identifier from an input string.
    pub fn identifier(value: &str) -> Self {
        Self {
            class: TokenClass::Identifier,
            value: value.to_string(),
        }
    }

    /// Construct a comment from an input string.
    pub fn comment(value: &str) -> Self {
        Self {
            class: TokenClass::Comment,
            value: value.to_string(),
        }
    }

    /// Construct an integer from an input string.
    pub fn integer(value: &str) -> Self {
        Self {
            class: TokenClass::Integer,
            value: value.to_string(),
        }
    }

    /// Construct a floating-point value from an input string.
    pub fn float(value: &str) -> Self {
        Self {
            class: TokenClass::Float,
            value: value.to_string(),
        }
    }

    /// Construct an opening square bracket.
    pub fn open_bracket() -> Self {
        Self {
            class: TokenClass::OpenBracket,
            value: '['.to_string(),
        }
    }

    /// Construct a closing square bracket.
    pub fn close_bracket() -> Self {
        Self {
            class: TokenClass::CloseBracket,
            value: ']'.to_string(),
        }
    }

    /// Construct an opening square brace.
    pub fn open_brace() -> Self {
        Self {
            class: TokenClass::OpenBrace,
            value: '{'.to_string(),
        }
    }

    /// Construct a closing square brace.
    pub fn close_brace() -> Self {
        Self {
            class: TokenClass::CloseBrace,
            value: '}'.to_string(),
        }
    }

    /// Construct an opening parenthesis.
    pub fn open_paren() -> Self {
        Self {
            class: TokenClass::OpenParen,
            value: '('.to_string(),
        }
    }

    /// Construct a closing parenthesis.
    pub fn close_paren() -> Self {
        Self {
            class: TokenClass::CloseParen,
            value: ')'.to_string(),
        }
    }

    /// Construct a semicolon.
    pub fn semicolon() -> Self {
        Self {
            class: TokenClass::Semicolon,
            value: ';'.to_string(),
        }
    }

    /// Construct a comma.
    pub fn comma() -> Self {
        Self {
            class: TokenClass::Comma,
            value: ','.to_string(),
        }
    }

    /// Construct a "gets" (assignment symbol).
    pub fn gets() -> Self {
        Self {
            class: TokenClass::Gets,
            value: "<-".to_string(),
        }
    }
}
