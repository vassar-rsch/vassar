// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Integration tests for the Vassar tokenizer.

use vsr_compile::tokenizer::{Token, Tokenizer};

/// Given an input `&str`, collect its tokens into a vector.
fn tokenize(string: &str) -> Vec<Token> {
    let mut output = Vec::new();
    let mut tokenizer = Tokenizer::from(string.to_string());
    while let Some(t) = tokenizer.next() {
        output.push(t);
    }
    output
}

#[test]
fn test_empty() {
    let tokens = tokenize("");
    assert_eq!(tokens.len(), 0);
}

#[test]
fn test_identifier_with_comment() {
    let tokens = tokenize("! this is a comment\nhello");
    assert_eq!(tokens, vec![Token::comment("! this is a comment"), Token::identifier("hello")]);
}

#[test]
fn test_identifier() {
    let tokens = tokenize("hello");
    assert_eq!(tokens, vec![Token::identifier("hello")]);
}

#[test]
fn test_declaration() {
    let tokens = tokenize("f64{8} input;");
    assert_eq!(tokens, vec![
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("8"),
        Token::close_brace(),
        Token::identifier("input"),
        Token::semicolon(),
    ]);
}

#[test]
fn test_integer_assignment() {
    let tokens = tokenize("i32{8} input <- [1, 2, 3, 4, 5, 6, 7, 8];");
    assert_eq!(tokens, vec![
        Token::identifier("i32"),
        Token::open_brace(),
        Token::integer("8"),
        Token::close_brace(),
        Token::identifier("input"),
        Token::gets(),
        Token::open_bracket(),
        Token::integer("1"),
        Token::comma(),
        Token::integer("2"),
        Token::comma(),
        Token::integer("3"),
        Token::comma(),
        Token::integer("4"),
        Token::comma(),
        Token::integer("5"),
        Token::comma(),
        Token::integer("6"),
        Token::comma(),
        Token::integer("7"),
        Token::comma(),
        Token::integer("8"),
        Token::close_bracket(),
        Token::semicolon(),
    ]);
}

#[test]
fn test_float_assignment() {
    let tokens = tokenize("f64{4} input <- [1.0, 2.0, 3.0, 4.0];");
    assert_eq!(tokens, vec![
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("4"),
        Token::close_brace(),
        Token::identifier("input"),
        Token::gets(),
        Token::open_bracket(),
        Token::float("1.0"),
        Token::comma(),
        Token::float("2.0"),
        Token::comma(),
        Token::float("3.0"),
        Token::comma(),
        Token::float("4.0"),
        Token::close_bracket(),
        Token::semicolon(),
    ]);
}

#[test]
fn test_multiple_assignment() {
    let tokens = tokenize("f64{4} input1 <- [1.0, 2.0, 3.0, 4.0]; f64{4} input2 <- [5.0, 6.0, 7.0, 8.0];");
    assert_eq!(tokens, vec![
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("4"),
        Token::close_brace(),
        Token::identifier("input1"),
        Token::gets(),
        Token::open_bracket(),
        Token::float("1.0"),
        Token::comma(),
        Token::float("2.0"),
        Token::comma(),
        Token::float("3.0"),
        Token::comma(),
        Token::float("4.0"),
        Token::close_bracket(),
        Token::semicolon(),
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("4"),
        Token::close_brace(),
        Token::identifier("input2"),
        Token::gets(),
        Token::open_bracket(),
        Token::float("5.0"),
        Token::comma(),
        Token::float("6.0"),
        Token::comma(),
        Token::float("7.0"),
        Token::comma(),
        Token::float("8.0"),
        Token::close_bracket(),
        Token::semicolon(),
    ]);
}

#[test]
fn test_multiple_assignment_with_newline() {
    let tokens = tokenize("f64{4} input1 <- [1.0, 2.0, 3.0, 4.0];\nf64{4} input2 <- [5.0, 6.0, 7.0, 8.0];");
    assert_eq!(tokens, vec![
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("4"),
        Token::close_brace(),
        Token::identifier("input1"),
        Token::gets(),
        Token::open_bracket(),
        Token::float("1.0"),
        Token::comma(),
        Token::float("2.0"),
        Token::comma(),
        Token::float("3.0"),
        Token::comma(),
        Token::float("4.0"),
        Token::close_bracket(),
        Token::semicolon(),
        Token::identifier("f64"),
        Token::open_brace(),
        Token::integer("4"),
        Token::close_brace(),
        Token::identifier("input2"),
        Token::gets(),
        Token::open_bracket(),
        Token::float("5.0"),
        Token::comma(),
        Token::float("6.0"),
        Token::comma(),
        Token::float("7.0"),
        Token::comma(),
        Token::float("8.0"),
        Token::close_bracket(),
        Token::semicolon(),
    ]);
}
