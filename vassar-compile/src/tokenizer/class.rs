// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Token class abstraction for the Vassar compiler.

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum TokenClass {
    /// Identifier.
    Identifier,

    /// Opening curly brace.
    OpenBrace,

    /// Closing curly brace.
    CloseBrace,

    /// Opening square bracket.
    OpenBracket,

    /// Closing square bracket.
    CloseBracket,

    /// Opening parenthesis.
    OpenParen,

    /// Closing parenthesis.
    CloseParen,

    /// Integer.
    Integer,

    /// Floating-point number.
    Float,

    /// Semicolon.
    Semicolon,

    /// Comma.
    Comma,

    /// Gets (assignment).
    Gets,

    /// Comment.
    Comment,
}
