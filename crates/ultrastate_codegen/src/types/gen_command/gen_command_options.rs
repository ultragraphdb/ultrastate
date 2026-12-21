// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the flags of a run say.

use std::path::PathBuf;

use ultrastate_tla::ObligationSettings;

use super::USAGE;
use crate::GenError;

/// The options of a run, as its flags give them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Options {
    pub multiple: bool,
    pub skip_obligations: bool,
    pub budget: u64,
    pub check_crate: bool,
    pub unsigned: bool,
    pub in_place: bool,
    pub standalone: bool,
    pub sizes: Option<PathBuf>,
    pub crate_name: Option<String>,
}

impl Options {
    /// The options `flags` give.
    ///
    /// # Errors
    /// [`GenError::Usage`] for an unknown flag or a value the flag does not take.
    pub(super) fn read(flags: &[String]) -> Result<Self, GenError> {
        let mut options = Self {
            multiple: false,
            skip_obligations: false,
            budget: ObligationSettings::new().budget(),
            check_crate: false,
            unsigned: false,
            in_place: false,
            standalone: false,
            sizes: None,
            crate_name: None,
        };
        for flag in flags {
            match flag.split_once('=') {
                Some((name, value)) => options.set(flag, name, value)?,
                None => options.turn_on(flag)?,
            }
        }
        Ok(options)
    }

    /// Turns the option `flag` on.
    fn turn_on(&mut self, flag: &str) -> Result<(), GenError> {
        let option = match flag {
            "--multiple_out_files" => &mut self.multiple,
            "--skip_obligations" => &mut self.skip_obligations,
            "--check_crate" => &mut self.check_crate,
            "--unsigned" => &mut self.unsigned,
            "--in_place" => &mut self.in_place,
            _ => return Err(unknown(flag)),
        };
        *option = true;
        Ok(())
    }

    /// Sets the option `name` of `flag` to `value`.
    fn set(&mut self, flag: &str, name: &str, value: &str) -> Result<(), GenError> {
        match name {
            "--obligation_budget" => {
                self.budget = value.parse().ok().filter(|n| *n > 0).ok_or_else(|| {
                    GenError::Usage(format!("{flag}: a budget of evaluations above 0"))
                })?;
            }
            "--sizes" => self.sizes = Some(PathBuf::from(value)),
            "--manifest" if value == "standalone" => self.standalone = true,
            "--manifest" => {
                return Err(GenError::Usage(format!(
                    "{flag}: the manifests inherit from UltraState's workspace, or are `standalone`"
                )));
            }
            "--folder_out_name" => {
                let valid = value.starts_with(|c: char| c.is_ascii_lowercase())
                    && value
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
                if !valid {
                    return Err(GenError::Usage(format!(
                        "{flag}: a crate name of lowercase letters, digits and `_`, starting with a letter"
                    )));
                }
                self.crate_name = Some(value.to_owned());
            }
            _ => return Err(unknown(flag)),
        }
        Ok(())
    }
}

/// The refusal of the flag `flag`.
fn unknown(flag: &str) -> GenError {
    GenError::Usage(format!("unknown flag {flag}\n{USAGE}"))
}
