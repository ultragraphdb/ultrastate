// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tokenizer for Rocq `Print` output under `Set Printing All` / `Fully Qualified`.

use crate::RustGenError;

/// A single lexical token from printed Gallina output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Token {
    Ident(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    ColonEq,
    Eq,
    FatArrow,
    Arrow,
    Pipe,
    Comma,
    Semi,
    Dot,
    At,
    Percent,
    Ellipsis,
    Eof,
}

/// Tokenizes `input` into [`Token`]s, preserving qualified identifiers (`a.b.c`).
pub(super) fn tokenize(place: &str, input: &str) -> Result<Vec<Token>, RustGenError> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        let ch = bytes[i];
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if ch == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i = skip_comment(place, bytes, i + 2)?;
            continue;
        }
        if let Some((tok, next)) = punct(bytes, i) {
            tokens.push(tok);
            i = next;
            continue;
        }
        if is_ident_start(ch) {
            let (ident, next) = read_ident(bytes, i);
            tokens.push(Token::Ident(ident));
            i = next;
            continue;
        }
        let rest = &input[i..];
        let bad = rest.chars().next().unwrap_or('?');
        return Err(RustGenError::at(
            place,
            format!("unexpected character `{bad}` in printed Rocq output"),
        ));
    }
    tokens.push(Token::Eof);
    Ok(tokens)
}

fn skip_comment(place: &str, bytes: &[u8], mut i: usize) -> Result<usize, RustGenError> {
    let mut depth = 1usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'(' && bytes[i + 1] == b'*' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'*' && bytes[i + 1] == b')' {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return Ok(i);
            }
        } else {
            i += 1;
        }
    }
    Err(RustGenError::at(
        place,
        "unterminated comment in Rocq output",
    ))
}

fn punct(bytes: &[u8], i: usize) -> Option<(Token, usize)> {
    let b = bytes[i];
    let b1 = bytes.get(i + 1).copied();
    let b2 = bytes.get(i + 2).copied();
    match (b, b1, b2) {
        (b'.', Some(b'.'), Some(b'.')) => Some((Token::Ellipsis, i + 3)),
        (b':', Some(b'='), _) => Some((Token::ColonEq, i + 2)),
        (b'=', Some(b'>'), _) => Some((Token::FatArrow, i + 2)),
        (b'-', Some(b'>'), _) => Some((Token::Arrow, i + 2)),
        (b'(', _, _) => Some((Token::LParen, i + 1)),
        (b')', _, _) => Some((Token::RParen, i + 1)),
        (b'{', _, _) => Some((Token::LBrace, i + 1)),
        (b'}', _, _) => Some((Token::RBrace, i + 1)),
        (b':', _, _) => Some((Token::Colon, i + 1)),
        (b'=', _, _) => Some((Token::Eq, i + 1)),
        (b'|', _, _) => Some((Token::Pipe, i + 1)),
        (b',', _, _) => Some((Token::Comma, i + 1)),
        (b';', _, _) => Some((Token::Semi, i + 1)),
        (b'.', _, _) => Some((Token::Dot, i + 1)),
        (b'@', _, _) => Some((Token::At, i + 1)),
        (b'%', _, _) => Some((Token::Percent, i + 1)),
        _ => None,
    }
}

fn is_ident_start(ch: u8) -> bool {
    ch.is_ascii_alphabetic() || ch == b'_' || ch >= 0x80
}

fn is_ident_part(ch: u8) -> bool {
    ch.is_ascii_alphanumeric() || ch == b'_' || ch == b'\'' || ch >= 0x80
}

fn read_ident(bytes: &[u8], start: usize) -> (String, usize) {
    let mut i = start;
    while i < bytes.len() {
        let is_dot = bytes[i] == b'.' && i + 1 < bytes.len() && is_ident_start(bytes[i + 1]);
        if is_ident_part(bytes[i]) || is_dot {
            i += 1;
        } else {
            break;
        }
    }
    let text = String::from_utf8_lossy(&bytes[start..i]).into_owned();
    (text, i)
}
