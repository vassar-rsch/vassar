// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Token class abstraction for the Vassar compiler.

use super::Motif;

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
}
