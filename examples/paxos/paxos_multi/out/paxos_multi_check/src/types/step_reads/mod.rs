// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 12:38:22 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 8346da1f85fd73384ca60ef64bf2184ba6f97d8edcadcf8a86f47d76afbb91ab

//! The type `StepReads`.

use ultrastate_reads::{ArmReads, CoreSource};
use ultrastate_tla::Obligations;

use crate::utils::core_files::CORE_FILES;
use crate::utils::node_fields::{same_field, NODE_FIELDS, TYPE_FIELDS};
use crate::{CheckError, Decode};

use paxos_multi::Node;

/// The fields of the node each arm of the generated `step` reads, found in the core's source as
/// it was compiled, against those the same arm of `Step` reads, found in the specification. The
/// check fails unless each arm reads, in the core, only fields it reads in the specification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepReads {
    arms: Vec<ArmReads>,
    failure: Option<String>,
}

impl StepReads {
    /// Compares the reads of the core's arms with those of `obligations`' arms.
    ///
    /// # Errors
    /// [`CheckError::Obligations`] on an inconsistency of the obligations.
    pub fn run(obligations: &Obligations<'_>) -> Result<Self, CheckError> {
        let unlike = fields_unlike(obligations)?;
        let read = CoreSource::parse(&CORE_FILES).and_then(|source| {
            Ok((
                source.arm_reads()?,
                unread(&source).or_else(|| unnamed(&source)),
            ))
        });
        Ok(match read {
            Err(error) => Self {
                arms: Vec::new(),
                failure: Some(format!("the reads of step are not known: {error}")),
            },
            Ok((arms, unnamed)) => Self {
                failure: unlike.or(unnamed).or_else(|| excess(&arms, obligations)),
                arms,
            },
        })
    }

    /// The reads of the core's arms, in `step`'s order.
    #[must_use]
    pub fn arms(&self) -> &[ArmReads] {
        &self.arms
    }

    /// The first arm that reads more in the core than in the specification, or why the reads
    /// cannot be compared.
    #[must_use]
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

/// The first field of the specification's `Node` that `NODE_FIELDS` names otherwise, or whose
/// change `same_field` shows at another position. `None` ties each position to one field on both
/// sides.
fn fields_unlike(obligations: &Obligations<'_>) -> Result<Option<String>, CheckError> {
    let pairs = obligations.field_pairs()?;
    let names = NODE_FIELDS.iter().map(|(_, name)| *name);
    if !names.eq(pairs.iter().map(|(name, _, _)| *name)) {
        return Ok(Some(
            "the fields of Node are not those of the specification".to_owned(),
        ));
    }
    for (at, (name, first, second)) in pairs.iter().enumerate() {
        let (Ok(a), Ok(b)) = (Node::decode(first), Node::decode(second)) else {
            return Ok(Some(format!(
                "two nodes unlike in the field {name} do not decode"
            )));
        };
        let unlike: Vec<usize> = (0..NODE_FIELDS.len())
            .filter(|&field| !same_field(&a, &b, field))
            .collect();
        let one_value = first.to_string() == second.to_string();
        if unlike != [at] && !(one_value && unlike.is_empty()) {
            return Ok(Some(format!(
                "the field {name} of Node is {unlike:?} in the core"
            )));
        }
    }
    Ok(None)
}

/// The first struct or variant of the core whose fields are not exactly those α reads. `None`
/// makes α one-to-one: no field of a value is hidden from it.
fn unread(source: &CoreSource) -> Option<String> {
    let exact = |name: &str, fields: &[&str]| {
        source
            .fields_of(name)
            .is_some_and(|found| found.iter().eq(fields))
    };
    let (name, _) = TYPE_FIELDS
        .iter()
        .find(|(name, fields)| !exact(name, fields))?;
    Some(format!("the fields of {name} are not those α reads"))
}

/// The first field of the core's `Node` that `same_field` does not read under its own name.
fn unnamed(source: &CoreSource) -> Option<String> {
    let names = NODE_FIELDS.iter().map(|(core, _)| *core);
    let reads = |name: &str| {
        (source.getter_reads(name))
            .is_some_and(|reads| reads.whole().is_none() && reads.fields().iter().eq([name]))
    };
    if !source.fields().iter().eq(names.clone()) {
        return Some("the fields of Node are not those α reads".to_owned());
    }
    let mut names = names;
    let wrong = names.find(|name| !reads(name))?;
    Some(format!(
        "the method {wrong} of Node does not read the field {wrong} alone"
    ))
}

/// The first difference that lets an arm of `arms` read more than its arm of `obligations`.
fn excess(arms: &[ArmReads], obligations: &Obligations<'_>) -> Option<String> {
    let specified = obligations.arms();
    if arms.len() != specified.len() {
        return Some(format!(
            "step has {} arms, Step {}",
            arms.len(),
            specified.len()
        ));
    }
    for arm in specified {
        let tag = arm.tag();
        let Some(reads) = arms.iter().find(|reads| reads.tag() == tag) else {
            return Some(format!("step has no arm {tag}"));
        };
        if let Some(why) = reads.whole() {
            return Some(format!("the arm {tag} of step may read every field: {why}"));
        }
        for field in reads.fields() {
            let name = (NODE_FIELDS.iter())
                .find(|(core, _)| core == field)
                .map(|(_, name)| *name);
            if !name.is_some_and(|name| arm.reads().iter().any(|read| read == name)) {
                return Some(format!(
                    "the arm {tag} of step reads {field}, and that of Step does not"
                ));
            }
        }
    }
    None
}
