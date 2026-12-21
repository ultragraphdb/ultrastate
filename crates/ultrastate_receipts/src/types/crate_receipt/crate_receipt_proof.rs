// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether the proof of an example covers the crate of a receipt.

use std::collections::BTreeMap;
use std::path::Path;

use crate::{CrateReceipt, Kind, ReceiptError, Record, Status};

impl CrateReceipt {
    /// The constants of the crate, as the receipt's line `- Bounds: <constants>` gives them;
    /// `None` without that line or without the receipt.
    pub fn constants(&self) -> Result<Option<String>, ReceiptError> {
        let Some(record) = Record::read(self.file())? else {
            return Ok(None);
        };
        Ok(record
            .text()
            .split('\n')
            .find_map(|line| {
                line.strip_prefix("- Bounds: ")
                    .filter(|rest| !rest.is_empty())
            })
            .map(str::to_owned))
    }

    /// Why the crate is not proved, as a sentence; `None` if it is: the receipt, whose status is
    /// `status`, and the proof's `record`, whose status is `of_record`, are both current, the
    /// receipt names constants, and both name the same SHA-256 for each module that both name.
    pub fn proof_of(
        &self,
        status: Status,
        record: &Path,
        of_record: Status,
    ) -> Result<Option<String>, ReceiptError> {
        let why = match (of_record, status) {
            (Status::NoProof, _) => "no proof".to_owned(),
            (Status::Unchecked, _) => "proof not checked: it has no record".to_owned(),
            (Status::Current, Status::Current) => return self.modules_agree(record),
            (Status::Current, _) => format!("not proved: the receipt is {status}"),
            _ => format!("not proved: the proof's record is {of_record}"),
        };
        Ok(Some(why))
    }

    /// Why the receipt and the proof's `record` do not prove the crate, given both are current.
    fn modules_agree(&self, record: &Path) -> Result<Option<String>, ReceiptError> {
        if self.constants()?.is_none() {
            let why = "not proved: the receipt names no constants";
            return Ok(Some(why.to_owned()));
        }
        let ours = module_values(self.file())?;
        let theirs = module_values(record)?;
        let shared: Vec<&String> = ours
            .keys()
            .filter(|name| theirs.contains_key(*name))
            .collect();
        if shared.is_empty() {
            let why = "not proved: the receipt and the proof's record name no module in common";
            return Ok(Some(why.to_owned()));
        }
        let others: Vec<&str> = shared
            .into_iter()
            .filter(|name| ours.get(*name) != theirs.get(*name))
            .map(String::as_str)
            .collect();
        if others.is_empty() {
            return Ok(None);
        }
        let others = others.join(", ");
        Ok(Some(format!(
            "not proved: the proof rests on another {others}"
        )))
    }
}

/// The SHA-256 the record in `file` names for each module, by the module's file name.
fn module_values(file: &Path) -> Result<BTreeMap<String, String>, ReceiptError> {
    let text = Record::read(file)?.unwrap_or_else(|| Record::new(""));
    Ok(text
        .named()
        .into_iter()
        .filter(|line| line.kind() == Kind::Module)
        .map(|line| (line.name().to_owned(), line.value().to_owned()))
        .collect())
}
