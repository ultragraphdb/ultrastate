// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rust tokens as text, spaced as the generator writes code, so that the searches of
//! `utils::code` read it: no space before `(`, `.` or a label's `:`. `rustfmt` lays it out.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// The text of `tokens`.
pub(crate) fn token_text(tokens: TokenStream) -> String {
    let mut out = String::new();
    write(tokens, &mut out);
    out
}

fn write(tokens: TokenStream, out: &mut String) {
    // The last token was a punctuation mark that the next one belongs to.
    let mut joined = true;
    for token in tokens {
        match token {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => (" {", "}"),
                    Delimiter::None => ("", ""),
                };
                out.push_str(open);
                write(group.stream(), out);
                out.push_str(close);
                joined = false;
            }
            TokenTree::Punct(mark) => {
                let c = mark.as_char();
                let tight = joined || matches!(c, '.' | ',' | ';' | ':' | '?' | '!');
                // `!=` and `:` of a path keep the space or lack of it their first character has.
                if !tight || (c == '!' && mark.spacing() == Spacing::Joint && !joined) {
                    out.push(' ');
                }
                out.push(c);
                joined = mark.spacing() == Spacing::Joint || c == '.' || out.ends_with("::");
            }
            TokenTree::Ident(_) | TokenTree::Literal(_) => {
                if !joined && !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&token.to_string());
                joined = false;
            }
        }
    }
}
