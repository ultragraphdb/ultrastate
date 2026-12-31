// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Recursive-descent parser for Rocq 9.3.1 `Print` blocks under `Set Printing All`.

use super::ast::{Arg, AstTerm, Binder, MatchBranch};
use super::ast_items::{PrintedDef, PrintedField, PrintedInductive, PrintedRecord, PrintedVariant};
use super::lexer::{tokenize, Token};
use super::parser_decode::{
    apply_arguments, decode_literal, peel_ctor_params, short_name, split_arguments,
    split_def_signature,
};
use crate::RustGenError;

const Z_ZERO: &str = "Corelib.Numbers.BinNums.Z0";
const BOOL_TRUE: &str = "Corelib.Init.Datatypes.true";
const BOOL_FALSE: &str = "Corelib.Init.Datatypes.false";

/// Parses a single `Print <qname>.` block (including trailing `Arguments` lines).
pub(super) fn parse_print_block(qname: &str, text: &str) -> Result<PrintedDef, RustGenError> {
    let trimmed = text.trim();
    if trimmed.starts_with("*** [") {
        return Err(RustGenError::at(
            qname,
            "an axiom or a `Parameter` has no Rust counterpart",
        ));
    }
    let (main_text, arg_lines) = split_arguments(trimmed);
    let tokens = tokenize(qname, main_text)?;
    if tokens.iter().any(|tok| matches!(tok, Token::Ellipsis)) {
        return Err(RustGenError::at(qname, "the term is cut to `...`"));
    }
    let mut parser = Parser::new(qname, tokens);
    if parser.peek_ident_is("Record") || parser.peek_ident_is("Class") {
        let record = parser.parse_record()?;
        parser.expect_end_of_item()?;
        Ok(PrintedDef::Record(record))
    } else if parser.peek_ident_is("Inductive") || parser.peek_ident_is("CoInductive") {
        let mut ind = parser.parse_inductive()?;
        parser.expect_end_of_item()?;
        apply_arguments(&mut ind, &arg_lines);
        Ok(PrintedDef::Inductive(ind))
    } else {
        parser.parse_definition(main_text)
    }
}

struct Parser<'a> {
    place: &'a str,
    tokens: Vec<Token>,
    pos: usize,
}

impl<'a> Parser<'a> {
    const fn new(place: &'a str, tokens: Vec<Token>) -> Self {
        Self {
            place,
            tokens,
            pos: 0,
        }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn peek_ident_is(&self, expected: &str) -> bool {
        matches!(self.peek(), Token::Ident(name) if name == expected)
    }

    fn bump(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: &Token) -> Result<(), RustGenError> {
        let got = self.bump();
        if &got == expected {
            Ok(())
        } else {
            Err(RustGenError::at(
                self.place,
                format!("expected {expected:?}, got {got:?}"),
            ))
        }
    }

    fn expect_end_of_item(&mut self) -> Result<(), RustGenError> {
        if matches!(self.peek(), Token::Dot) {
            let _dot = self.bump();
        }
        if matches!(self.peek(), Token::Eof) {
            Ok(())
        } else {
            Err(RustGenError::at(
                self.place,
                format!("unexpected trailing token {:?}", self.peek()),
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, RustGenError> {
        let tok = self.bump();
        if let Token::Ident(name) = tok {
            Ok(name)
        } else {
            Err(RustGenError::at(
                self.place,
                format!("expected identifier, got {tok:?}"),
            ))
        }
    }

    fn parse_record(&mut self) -> Result<PrintedRecord, RustGenError> {
        let _kw = self.expect_ident()?;
        let name = short_name(&self.expect_ident()?).to_owned();
        let params = self.parse_header_binders()?;
        self.expect(&Token::Colon)?;
        let sort = self.expect_ident()?;
        self.expect(&Token::ColonEq)?;
        let constructor = short_name(&self.expect_ident()?).to_owned();
        self.expect(&Token::LBrace)?;
        let mut fields = Vec::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            let fname = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let fty = self.parse_expr()?;
            fields.push(PrintedField::new(fname, fty));
            if matches!(self.peek(), Token::Semi) {
                let _semi = self.bump();
            }
        }
        self.expect(&Token::RBrace)?;
        Ok(PrintedRecord::new(name, params, sort, constructor, fields))
    }

    fn parse_inductive(&mut self) -> Result<PrintedInductive, RustGenError> {
        let kw = self.expect_ident()?;
        let coinductive = kw == "CoInductive";
        let name = short_name(&self.expect_ident()?).to_owned();
        let params = self.parse_header_binders()?;
        self.expect(&Token::Colon)?;
        let sort = self.expect_ident()?;
        self.expect(&Token::ColonEq)?;
        if matches!(self.peek(), Token::Pipe) {
            let _pipe = self.bump();
        }
        let mut variants = Vec::new();
        while !matches!(self.peek(), Token::Dot | Token::Eof) {
            if self.peek_ident_is("with") {
                return Err(RustGenError::at(
                    self.place,
                    "mutual inductive types have no Rust counterpart",
                ));
            }
            let vname = short_name(&self.expect_ident()?).to_owned();
            self.expect(&Token::Colon)?;
            let vty = self.parse_expr()?;
            variants.push(PrintedVariant::new(vname, peel_ctor_params(vty)));
            if matches!(self.peek(), Token::Pipe) {
                let _pipe = self.bump();
            } else {
                break;
            }
        }
        if self.peek_ident_is("with") {
            return Err(RustGenError::at(
                self.place,
                "mutual inductive types have no Rust counterpart",
            ));
        }
        Ok(PrintedInductive::new(
            name,
            params,
            sort,
            coinductive,
            variants,
        ))
    }

    fn parse_definition(&self, main_text: &str) -> Result<PrintedDef, RustGenError> {
        let (name_part, rest) = main_text
            .split_once('=')
            .ok_or_else(|| RustGenError::at(self.place, "unexpected Print output without `=`"))?;
        let name = name_part.trim().to_owned();
        let (body_text, ty_text) = split_def_signature(rest).ok_or_else(|| {
            RustGenError::at(self.place, "unexpected Print output without type signature")
        })?;
        let mut bp = Parser::new(self.place, tokenize(self.place, body_text)?);
        let body = bp.parse_expr()?;
        if !matches!(bp.peek(), Token::Eof) {
            return Err(RustGenError::at(
                self.place,
                format!("unexpected trailing token {:?} in body", bp.peek()),
            ));
        }
        let mut tp = Parser::new(self.place, tokenize(self.place, ty_text)?);
        let ty = tp.parse_expr()?;
        if !matches!(tp.peek(), Token::Eof) {
            return Err(RustGenError::at(
                self.place,
                format!("unexpected trailing token {:?} in type", tp.peek()),
            ));
        }
        Ok(PrintedDef::Definition { name, body, ty })
    }

    fn parse_header_binders(&mut self) -> Result<Vec<Binder>, RustGenError> {
        let mut binders = Vec::new();
        while matches!(self.peek(), Token::LParen | Token::LBrace) {
            binders.extend(self.parse_binder_group()?);
        }
        Ok(binders)
    }

    fn parse_binder_group(&mut self) -> Result<Vec<Binder>, RustGenError> {
        let implicit = matches!(self.peek(), Token::LBrace);
        let close = if implicit {
            Token::RBrace
        } else {
            Token::RParen
        };
        let _open = self.bump();
        let mut names = Vec::new();
        while let Token::Ident(_) = self.peek() {
            names.push(self.expect_ident()?);
        }
        self.expect(&Token::Colon)?;
        let ty = self.parse_expr()?;
        self.expect(&close)?;
        Ok(names
            .into_iter()
            .map(|name| Binder::new(name, ty.clone(), implicit))
            .collect())
    }

    fn parse_binders_until(&mut self, stop: &Token) -> Result<Vec<Binder>, RustGenError> {
        let mut binders = Vec::new();
        while self.peek() != stop && !matches!(self.peek(), Token::Eof) {
            if matches!(self.peek(), Token::LParen | Token::LBrace) {
                binders.extend(self.parse_binder_group()?);
            } else {
                let mut names = Vec::new();
                while let Token::Ident(_) = self.peek() {
                    if self.peek() == stop {
                        break;
                    }
                    names.push(self.expect_ident()?);
                }
                let ty = if matches!(self.peek(), Token::Colon) {
                    let _colon = self.bump();
                    self.parse_expr()?
                } else {
                    AstTerm::Ident("_unknown".to_owned())
                };
                for name in names {
                    binders.push(Binder::new(name, ty.clone(), false));
                }
            }
        }
        Ok(binders)
    }

    fn parse_expr(&mut self) -> Result<AstTerm, RustGenError> {
        let term = if self.peek_ident_is("fun") {
            let _kw = self.bump();
            let binders = self.parse_binders_until(&Token::FatArrow)?;
            self.expect(&Token::FatArrow)?;
            AstTerm::Fun {
                binders,
                body: Box::new(self.parse_expr()?),
            }
        } else if self.peek_ident_is("forall") {
            let _kw = self.bump();
            let binders = self.parse_binders_until(&Token::Comma)?;
            self.expect(&Token::Comma)?;
            AstTerm::Forall {
                binders,
                body: Box::new(self.parse_expr()?),
            }
        } else if self.peek_ident_is("let") {
            self.parse_let()?
        } else if self.peek_ident_is("fix") || self.peek_ident_is("cofix") {
            let kw = self.expect_ident()?;
            return Err(RustGenError::at(
                self.place,
                format!("`{kw}` has no Rust counterpart"),
            ));
        } else {
            self.parse_app()?
        };
        if matches!(self.peek(), Token::Arrow) {
            let _arrow = self.bump();
            return Ok(AstTerm::Forall {
                binders: vec![Binder::new("_".to_owned(), term, false)],
                body: Box::new(self.parse_expr()?),
            });
        }
        if matches!(self.peek(), Token::Colon) {
            let _colon = self.bump();
            let _ty = self.parse_expr()?;
        }
        Ok(term)
    }

    fn parse_let(&mut self) -> Result<AstTerm, RustGenError> {
        let _kw = self.bump();
        let name = self.expect_ident()?;
        let ty = if matches!(self.peek(), Token::Colon) {
            let _colon = self.bump();
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        self.expect(&Token::ColonEq)?;
        let value = self.parse_expr()?;
        if !self.peek_ident_is("in") {
            return Err(RustGenError::at(self.place, "expected `in` after `let`"));
        }
        let _in = self.bump();
        let body = self.parse_expr()?;
        Ok(AstTerm::Let {
            name,
            ty,
            value: Box::new(value),
            body: Box::new(body),
        })
    }

    fn parse_app(&mut self) -> Result<AstTerm, RustGenError> {
        let (head, explicit_implicit) = self.parse_atom()?;
        let mut args = Vec::new();
        while self.starts_atom() {
            let (arg, _) = self.parse_atom()?;
            args.push(Arg::new(arg));
        }
        if args.is_empty() && !explicit_implicit {
            return Ok(head);
        }
        Ok(decode_literal(head, args, explicit_implicit))
    }

    fn starts_atom(&self) -> bool {
        match self.peek() {
            Token::Ident(name) => !matches!(
                name.as_str(),
                "in" | "end"
                    | "with"
                    | "return"
                    | "as"
                    | "else"
                    | "then"
                    | "forall"
                    | "fun"
                    | "let"
                    | "fix"
                    | "cofix"
            ),
            Token::LParen | Token::At => true,
            Token::RParen
            | Token::LBrace
            | Token::RBrace
            | Token::Colon
            | Token::ColonEq
            | Token::Eq
            | Token::FatArrow
            | Token::Arrow
            | Token::Pipe
            | Token::Comma
            | Token::Semi
            | Token::Dot
            | Token::Percent
            | Token::Ellipsis
            | Token::Eof => false,
        }
    }

    fn parse_atom(&mut self) -> Result<(AstTerm, bool), RustGenError> {
        let explicit_implicit = if matches!(self.peek(), Token::At) {
            let _at = self.bump();
            true
        } else {
            false
        };
        let tok = self.peek().clone();
        let term = match tok {
            Token::LParen => {
                let _open = self.bump();
                let inner = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                inner
            }
            Token::Ident(name) if name == "match" => self.parse_match()?,
            Token::Ident(name) if name == Z_ZERO => {
                let _tok = self.bump();
                AstTerm::Int(0)
            }
            Token::Ident(name) if name == BOOL_TRUE => {
                let _tok = self.bump();
                AstTerm::Bool(true)
            }
            Token::Ident(name) if name == BOOL_FALSE => {
                let _tok = self.bump();
                AstTerm::Bool(false)
            }
            Token::Ident(name) if matches!(name.as_str(), "Set" | "Prop" | "Type") => {
                let _tok = self.bump();
                AstTerm::Sort(name)
            }
            Token::Ident(name) => {
                let _tok = self.bump();
                AstTerm::Ident(name)
            }
            Token::RParen
            | Token::LBrace
            | Token::RBrace
            | Token::Colon
            | Token::ColonEq
            | Token::Eq
            | Token::FatArrow
            | Token::Arrow
            | Token::Pipe
            | Token::Comma
            | Token::Semi
            | Token::Dot
            | Token::At
            | Token::Percent
            | Token::Ellipsis
            | Token::Eof => {
                return Err(RustGenError::at(
                    self.place,
                    format!("unexpected token {tok:?} in term"),
                ));
            }
        };
        Ok((term, explicit_implicit))
    }

    fn parse_match(&mut self) -> Result<AstTerm, RustGenError> {
        let _kw = self.bump();
        let scrutinee = self.parse_expr()?;
        let has_as = if self.peek_ident_is("as") {
            let _as = self.bump();
            let _x = self.expect_ident()?;
            true
        } else {
            false
        };
        if self.peek_ident_is("in") {
            let _in = self.bump();
            while !self.peek_ident_is("return")
                && !self.peek_ident_is("with")
                && !matches!(self.peek(), Token::Eof)
            {
                let _skip = self.bump();
            }
            if matches!(self.peek(), Token::Eof) {
                return Err(RustGenError::at(
                    self.place,
                    "unterminated `in` clause in `match`",
                ));
            }
        }
        let ret = if self.peek_ident_is("return") {
            let _ret = self.bump();
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        if !self.peek_ident_is("with") {
            return Err(RustGenError::at(self.place, "expected `with` in `match`"));
        }
        let _with = self.bump();
        if matches!(self.peek(), Token::Pipe) {
            let _pipe = self.bump();
        }
        let mut branches = Vec::new();
        while !self.peek_ident_is("end") && !matches!(self.peek(), Token::Eof) {
            if matches!(self.peek(), Token::At) {
                let _at = self.bump();
            }
            let ctor = self.expect_ident()?;
            let mut binders = Vec::new();
            while !matches!(self.peek(), Token::FatArrow | Token::Eof) {
                binders.push(self.expect_ident()?);
            }
            self.expect(&Token::FatArrow)?;
            let body = self.parse_expr()?;
            branches.push(MatchBranch::new(ctor, binders, body));
            if matches!(self.peek(), Token::Pipe) {
                let _pipe = self.bump();
            }
        }
        if !self.peek_ident_is("end") {
            return Err(RustGenError::at(self.place, "expected `end` in `match`"));
        }
        let _end = self.bump();
        Ok(AstTerm::Match {
            scrutinee: Box::new(scrutinee),
            has_as,
            ret,
            branches,
        })
    }
}
