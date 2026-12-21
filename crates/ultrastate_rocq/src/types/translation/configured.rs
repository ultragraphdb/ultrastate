// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::path::Path;

use tla_tools_parser::{ConfigValue, parse_config};
use tla_tools_resolve::DefId;
use ultrastate_tla::TlaModule;

use crate::RocqError;
use crate::types::ir::Ty;
use crate::types::proof_text::ProofText;

/// What the configurations tell of a specification: the type of each constant, and the
/// definitions they replace.
#[derive(Debug, Default)]
pub(super) struct Configured {
    pub(super) constants: HashMap<String, Ty>,
    pub(super) replaced: HashMap<DefId, DefId>,
}

impl Configured {
    /// What the configurations that `proof` names tell, paths from the folder `rocq`. An error
    /// where one gives a constant neither a number nor a truth value, or where two give it values
    /// of two types or replace other definitions.
    pub(super) fn read(
        rocq: &Path,
        proof: &ProofText,
        module: &TlaModule,
    ) -> Result<Self, RocqError> {
        let mut read: Option<Self> = None;
        for name in proof.configurations() {
            let one = Self::of(&rocq.join(name), module)?;
            let is_other = read.as_ref().is_some_and(|known| {
                known.constants != one.constants || known.replaced != one.replaced
            });
            if is_other {
                let what = format!(
                    "{name}, which gives constants of other types than the configuration before"
                );
                return Err(RocqError::new(&what, None));
            }
            read = Some(one);
        }
        Ok(read.unwrap_or_default())
    }

    fn of(path: &Path, module: &TlaModule) -> Result<Self, RocqError> {
        let refuse = |what: String| RocqError::new(&format!("{}: {what}", path.display()), None);
        let text = std::fs::read_to_string(path).map_err(|error| refuse(error.to_string()))?;
        let config = parse_config(&text).map_err(|error| refuse(error.to_string()))?;
        let mut found = Self::default();
        for constant in &config.constants {
            let ty = match constant.value {
                ConfigValue::Int(_) => Ty::Int,
                ConfigValue::Bool(_) => Ty::Bool,
                ConfigValue::Str(_) | ConfigValue::ModelValue(_) | ConfigValue::Set(_) => {
                    let what = "which is neither a number nor a truth value";
                    return Err(refuse(format!("the constant {}, {what}", constant.name)));
                }
            };
            let _former = found.constants.insert(constant.name.to_string(), ty);
        }
        for substitution in &config.substitutions {
            let (name, target) = (substitution.name.as_str(), substitution.target.as_str());
            let within = substitution.module.as_ref().map(|within| within.as_str());
            let old = definitions(module, name, within);
            let new = module.definition(target);
            let (false, Some(new)) = (old.is_empty(), new) else {
                return Err(refuse(format!(
                    "{name} <- {target}, where one of them is no definition"
                )));
            };
            found.replaced.extend(old.into_iter().map(|old| (old, new)));
        }
        Ok(found)
    }
}

/// The definitions of the name `name`, of the module `within` if it is given, each instance's
/// among them.
fn definitions(module: &TlaModule, name: &str, within: Option<&str>) -> Vec<DefId> {
    let Some(within) = within else {
        return module.definition(name).into_iter().collect();
    };
    let count = u32::try_from(module.spec().defs.len()).unwrap_or(u32::MAX);
    let all = (0..count).map(DefId);
    all.filter(|def| {
        let last = module.definition_name(*def).rsplit('!').next();
        last == Some(name) && module.definition_location(*def).module() == within
    })
    .collect()
}
