// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The named lines the receipt of the scheduled models would hold.

use crate::utils::pins::tla_rs_pin;
use crate::{NamedLine, ReceiptError, ScheduledReceipt};

impl ScheduledReceipt {
    /// What the receipt would name in the checkout: the named lines above the entries, then for
    /// each scheduled row, in the table's order, a line `## <id>` and the named lines of its
    /// entry, or a line `! <why>` when they cannot be told. An error when the pin of tla-rs, the
    /// list of refused errors or the table cannot be read.
    pub fn names(&self) -> Result<String, ReceiptError> {
        let _pin = tla_rs_pin(&self.root)?;
        let expected = self.expected()?;
        let mut text = String::new();
        for (kind, name, value) in &expected.top {
            let Some(value) = value else {
                let why = format!("the checkout has no {kind} `{name}`");
                return Err(ReceiptError::invalid(why));
            };
            text.push_str(&format!("{}\n", NamedLine::new(*kind, name, value)));
        }
        for (id, named) in &expected.rows {
            text.push_str(&format!("## {id}\n"));
            let lines: Result<Vec<NamedLine>, String> = named.clone().and_then(|values| {
                values
                    .into_iter()
                    .map(|(kind, name, value)| match value {
                        Some(value) => Ok(NamedLine::new(kind, &name, value)),
                        None => Err(format!("the checkout has no {kind} `{name}`")),
                    })
                    .collect()
            });
            match lines {
                Ok(lines) => lines
                    .iter()
                    .for_each(|line| text.push_str(&format!("{line}\n"))),
                Err(why) => text.push_str(&format!("! {why}\n")),
            }
        }
        Ok(text)
    }
}
