// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The table of the gate's models, `conformance/expected.tsv`.

use std::path::Path;

use crate::utils::text_files::read_text;
use crate::ReceiptError;

/// A table of tab-separated fields, its first line naming the columns. Blank lines and lines
/// that start with `#` are skipped.
pub(super) struct Table {
    rows: Vec<TableRow>,
}

/// A row of the table: its line, and its fields under the columns' names.
pub(super) struct TableRow {
    line: String,
    fields: Vec<(String, String)>,
}

impl Table {
    /// The table in `file`.
    pub(super) fn read(file: &Path) -> Result<Self, ReceiptError> {
        let text = read_text(file)?;
        let mut lines = text
            .split('\n')
            .filter(|line| !line.is_empty() && !line.starts_with('#'));
        let columns: Vec<&str> = lines
            .next()
            .map(|line| line.split('\t').collect())
            .unwrap_or_default();
        let rows = lines
            .map(|line| TableRow {
                line: line.to_owned(),
                fields: columns
                    .iter()
                    .zip(line.split('\t'))
                    .map(|(column, field)| ((*column).to_owned(), field.to_owned()))
                    .collect(),
            })
            .collect();
        Ok(Self { rows })
    }

    /// The rows below the line of the columns, in order.
    pub(super) fn rows(&self) -> &[TableRow] {
        &self.rows
    }
}

impl TableRow {
    /// The line of the row.
    pub(super) fn line(&self) -> &str {
        &self.line
    }

    /// The field under `column`; `None` where the row is shorter. A repeated column gives its
    /// last field.
    pub(super) fn get(&self, column: &str) -> Option<&str> {
        self.fields
            .iter()
            .rev()
            .find(|(name, _)| name == column)
            .map(|(_, field)| field.as_str())
    }
}
