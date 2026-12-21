// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The list of the receipts, `conformance/receipts.tsv`.

use std::collections::BTreeSet;
use std::path::Path;

use crate::utils::text_files::read_text;
use crate::{CrateReceipt, ListRow, ReceiptError};

/// The rows of the receipt list, each naming a receipt and the make targets that write and
/// verify it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptList {
    rows: Vec<ListRow>,
}

impl ReceiptList {
    /// The list's path from the root.
    pub const FILE: &'static str = "conformance/receipts.tsv";
    /// The names of its columns, on its first line.
    const COLUMNS: [&'static str; 4] = ["file", "write", "verify", "push"];

    /// The list at `root`; an error for a line that is malformed, repeats a file or a name, or
    /// names a make target that the root's makefile lacks.
    pub fn read(root: &Path) -> Result<Self, ReceiptError> {
        let list = Self::FILE;
        let text = read_text(&root.join(list))?;
        let mut lines = text
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>());
        if lines.next().as_deref() != Some(&Self::COLUMNS[..]) {
            let columns = Self::COLUMNS.join(", ");
            let why = format!("{list}: the first line does not name the columns {columns}");
            return Err(ReceiptError::invalid(why));
        }
        let targets = make_targets(root)?;
        let (mut rows, mut names) = (Vec::new(), BTreeSet::new());
        for fields in lines {
            let [file, write, verify, push] = fields[..] else {
                return Err(malformed(&fields));
            };
            if push != "fails" && push != "reports" {
                return Err(malformed(&fields));
            }
            let row = ListRow::new(file, write, verify, push == "fails");
            if !row.scheduled() && !CrateReceipt::KINDS.iter().any(|kind| file.ends_with(kind)) {
                return Err(ReceiptError::invalid(format!(
                    "{list}: {file} is no receipt"
                )));
            }
            if !names.insert(row.name().to_owned()) {
                let why = format!("{list}: {} is listed twice", row.name());
                return Err(ReceiptError::invalid(why));
            }
            let verifying = (verify != ListRow::NO_TARGET).then_some(verify);
            for target in std::iter::once(write).chain(verifying) {
                if !targets.contains(target) {
                    let why = format!("{list}: {file}: the makefile has no target `{target}`");
                    return Err(ReceiptError::invalid(why));
                }
            }
            rows.push(row);
        }
        Ok(Self { rows })
    }

    /// The rows, in the list's order.
    #[must_use]
    pub fn rows(&self) -> &[ListRow] {
        &self.rows
    }
}

/// The error of a line that is not a file, two make targets and `fails` or `reports`.
fn malformed(fields: &[&str]) -> ReceiptError {
    ReceiptError::invalid(format!(
        "{}: `{}` is not a file, two make targets and `fails` or `reports`",
        ReceiptList::FILE,
        fields.join(" ")
    ))
}

/// The targets of the root's makefile: each line's leading run of word characters and dashes
/// that a colon follows.
fn make_targets(root: &Path) -> Result<BTreeSet<String>, ReceiptError> {
    let makefile = read_text(&root.join("makefile"))?;
    Ok(makefile
        .split('\n')
        .filter_map(|line| {
            let length = line
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .map(char::len_utf8)
                .sum::<usize>();
            (length > 0 && line[length..].starts_with(':')).then(|| line[..length].to_owned())
        })
        .collect())
}
