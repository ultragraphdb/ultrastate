// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Text laid out within a width: a group stands on one line where it fits, else each of its
//! breaks begins a line.

/// The width of a generated line.
const WIDTH: usize = 116;

#[derive(Clone, Debug)]
pub(crate) enum Doc {
    Text(String),
    /// A space, or a new line in a group that does not fit.
    Break,
    /// A new line.
    Line,
    /// A space before an item, or a new line where the item does not fit on this one.
    Fill(Box<Doc>),
    Row(Vec<Doc>),
    /// The new lines in it are indented by two more.
    Indent(Box<Doc>),
    Group(Box<Doc>),
}

impl Doc {
    pub(crate) fn text(text: &str) -> Self {
        Self::Text(text.to_owned())
    }

    pub(crate) fn group(items: Vec<Doc>) -> Self {
        Self::Group(Box::new(Self::Row(items)))
    }

    pub(crate) fn indent(items: Vec<Doc>) -> Self {
        Self::Indent(Box::new(Self::Row(items)))
    }

    pub(crate) fn parens(self) -> Self {
        Self::Row(vec![
            Self::text("("),
            Self::Indent(Box::new(self)),
            Self::text(")"),
        ])
    }

    /// `items` with `between` after each but the last, and a break after that.
    pub(crate) fn joined(items: Vec<Doc>, between: &str) -> Self {
        let last = items.len().saturating_sub(1);
        let mut row = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            row.push(item);
            if index < last {
                row.push(Self::text(between));
                row.push(Self::Break);
            }
        }
        Self::Row(row)
    }

    /// The text, its first line begun at column `column` and the others indented by `indent`.
    pub(crate) fn render(&self, column: usize, indent: usize) -> String {
        let mut out = Out {
            text: String::new(),
            column,
        };
        self.write(indent, false, &mut out);
        out.text
    }

    fn write(&self, indent: usize, is_flat: bool, out: &mut Out) {
        match self {
            Self::Text(text) => {
                out.text.push_str(text);
                out.column += text.chars().count();
            }
            Self::Break if is_flat => {
                out.text.push(' ');
                out.column += 1;
            }
            Self::Break | Self::Line => {
                out.text.push('\n');
                out.text.push_str(&" ".repeat(indent));
                out.column = indent;
            }
            Self::Fill(item) => {
                let fits = item
                    .width()
                    .is_some_and(|width| out.column + 1 + width <= WIDTH);
                let before = if is_flat || fits {
                    Self::text(" ")
                } else {
                    Self::Line
                };
                before.write(indent, is_flat, out);
                item.write(indent, is_flat || fits, out);
            }
            Self::Row(items) => items
                .iter()
                .for_each(|item| item.write(indent, is_flat, out)),
            Self::Indent(inner) => inner.write(indent + 2, is_flat, out),
            Self::Group(inner) => {
                let fits = inner
                    .width()
                    .is_some_and(|width| out.column + width <= WIDTH);
                inner.write(indent, is_flat || fits, out);
            }
        }
    }

    /// The width on one line; nothing where a line must end.
    fn width(&self) -> Option<usize> {
        match self {
            Self::Text(text) => Some(text.chars().count()),
            Self::Break => Some(1),
            Self::Line => None,
            Self::Fill(item) => item.width().map(|width| width + 1),
            Self::Row(items) => items.iter().map(Self::width).sum(),
            Self::Indent(inner) | Self::Group(inner) => inner.width(),
        }
    }
}

struct Out {
    text: String,
    column: usize,
}
