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
// Content:    sha256 8d27d14a47e7c576af220e1d218d230963d6982158f2ee215d0e90325062345c

//! The type `AlphaCheck`.

use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::ops::Range;

use ultrastate_tla::{Oracle, OracleError, Value, ValueKey};

use crate::{Alpha, AlphaCount, Decode};

/// α checked on its own, without an exploration: α of `init_node(p)` against `tla-rs`'s
/// `InitNode(p)` for each node id `p`, and over every value of a type, that α maps no two values
/// to one, that the values number as many as the type's TLA+ set, that each lies in the set
/// where the specification names it, and that decoding α of each value gives the value back. It keeps each type's counts, the types it does not
/// enumerate with the reason, and every failure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AlphaCheck {
    init_nodes: usize,
    counts: Vec<AlphaCount>,
    skipped: Vec<(String, String)>,
    failures: Vec<String>,
}

impl AlphaCheck {
    /// Compares α of `init(p)` with `InitNode(p)` by `tla-rs`'s equality for each node id `p`
    /// of `ids`, and `init(p)` with the value `InitNode(p)` decodes to; a failure names `p` and
    /// what differs.
    pub fn init_nodes<N, F>(&mut self, oracle: &Oracle, ids: Range<i32>, init: F)
    where
        N: Alpha + Decode + PartialEq + Debug,
        F: Fn(i32) -> N,
    {
        for p in ids {
            self.init_nodes += 1;
            let failure = match init_node_differs(oracle, p, &init(p)) {
                Ok(differs) => differs,
                Err(error) => Some(format!("the oracle failed on InitNode({p}): {error}")),
            };
            self.failures.extend(failure);
        }
    }

    /// Checks α over `values`, every value of the type `name`, whose TLA+ set has `expected`
    /// values and is the definition `set` where the specification names one: the values number
    /// `expected`, α maps no two of them to one value, decoding each α value gives its value,
    /// and with `set`, each α value lies in the set and the set holds no other.
    pub fn values<T: Alpha + Decode + PartialEq + Debug>(
        &mut self,
        oracle: &Oracle,
        (name, set): (&str, Option<&str>),
        expected: usize,
        values: &[T],
    ) {
        let keys = match keys(oracle, values) {
            Ok(keys) => keys,
            Err(error) => {
                self.failures
                    .push(format!("α failed on a value of {name}: {error}"));
                return;
            }
        };
        if values.len() != expected {
            self.failures.push(format!(
                "{name}: {} values enumerated, of the {expected} of its type",
                values.len()
            ));
        }
        let distinct = self.distinct(name, values, &keys);
        let in_type = set.map(|set| self.in_type(oracle, (name, set), values, &keys));
        let decoded = self.decoded(name, values, &keys);
        self.counts.push(AlphaCount::new(
            name,
            (values.len(), expected),
            (distinct, decoded),
            in_type,
        ));
    }

    /// Notes that the type `name` is not enumerated, and why.
    pub fn skip(&mut self, name: &str, reason: &str) {
        self.skipped.push((name.to_owned(), reason.to_owned()));
    }

    /// The node ids whose initial state was compared.
    #[must_use]
    pub fn init_nodes_compared(&self) -> usize {
        self.init_nodes
    }

    /// The counts of each type enumerated, in the order checked.
    #[must_use]
    pub fn counts(&self) -> &[AlphaCount] {
        &self.counts
    }

    /// The types not enumerated, each with the reason.
    #[must_use]
    pub fn skipped(&self) -> &[(String, String)] {
        &self.skipped
    }

    /// The failures, in the order found.
    #[must_use]
    pub fn failures(&self) -> &[String] {
        &self.failures
    }

    /// The number of distinct values among `keys`, the keys of α of `values`; unless it is the
    /// number of values, a failure names the first two values α maps to one.
    #[expect(
        clippy::mutable_key_type,
        reason = "a ValueKey hashes by a fingerprint fixed when it is built"
    )]
    fn distinct<T: Debug>(&mut self, name: &str, values: &[T], keys: &[ValueKey]) -> usize {
        let mut first = HashMap::new();
        let mut shared = None;
        for (i, key) in keys.iter().enumerate() {
            let j = *first.entry(key).or_insert(i);
            if j != i && shared.is_none() {
                shared = Some((j, i));
            }
        }
        let distinct = first.len();
        if distinct != values.len() {
            let (j, i) = shared.unwrap_or_default();
            self.failures.push(format!(
                "α maps two values of {name} to one\nfirst: {:?}\nsecond: {:?}\nboth as: {}",
                values[j],
                values[i],
                keys[i].value()
            ));
        }
        distinct
    }

    /// The number of `values` that decoding their α values, `keys`, gives back; a failure names
    /// the first that it does not.
    fn decoded<T: Decode + PartialEq + Debug>(
        &mut self,
        name: &str,
        values: &[T],
        keys: &[ValueKey],
    ) -> usize {
        let mut decoded = 0;
        let mut first = None;
        for (value, key) in values.iter().zip(keys) {
            match T::decode(key.value()) {
                Ok(back) if back == *value => decoded += 1,
                found => {
                    first = first.or(Some((value, key, found)));
                }
            }
        }
        if let Some((value, key, found)) = first {
            self.failures.push(format!(
                "decoding α of the {name} {value:?} gives {found:?}\nα: {}",
                key.value()
            ));
        }
        decoded
    }

    /// The number of `keys`, the keys of α of `values`, in the set the definition `set` names; a
    /// failure names the first value outside it, and the set's size when it is not the number of
    /// values.
    #[expect(
        clippy::mutable_key_type,
        reason = "a ValueKey hashes by a fingerprint fixed when it is built"
    )]
    fn in_type<T: Debug>(
        &mut self,
        oracle: &Oracle,
        (name, set): (&str, &str),
        values: &[T],
        keys: &[ValueKey],
    ) -> usize {
        let members = match members(oracle, set) {
            Ok(members) => members,
            Err(error) => {
                self.failures
                    .push(format!("the oracle failed on the set {set}: {error}"));
                return 0;
            }
        };
        let inside = keys.iter().filter(|key| members.contains(*key)).count();
        let outside = values
            .iter()
            .zip(keys)
            .find(|(_, key)| !members.contains(*key));
        if let Some((value, key)) = outside {
            self.failures.push(format!(
                "α of the {name} {value:?} is {}, which is not in {set}",
                key.value()
            ));
        }
        if members.len() != values.len() {
            self.failures.push(format!(
                "{set} has {} values in tla-rs, of which {} are enumerated",
                members.len(),
                values.len()
            ));
        }
        inside
    }
}

/// The keys of α of `values`.
fn keys<T: Alpha>(oracle: &Oracle, values: &[T]) -> Result<Vec<ValueKey>, OracleError> {
    values
        .iter()
        .map(|value| ValueKey::new(value.alpha(oracle)?))
        .collect()
}

/// The keys of the elements of the set the definition `set` names.
fn members(oracle: &Oracle, set: &str) -> Result<HashSet<ValueKey>, OracleError> {
    oracle
        .elements(set)?
        .into_iter()
        .map(ValueKey::new)
        .collect()
}

/// `None` when α of `node` equals `InitNode(p)`; else the difference, naming `p`, the node and
/// both values.
fn init_node_differs<N: Alpha + Decode + PartialEq + Debug>(
    oracle: &Oracle,
    p: i32,
    node: &N,
) -> Result<Option<String>, OracleError> {
    let generated = node.alpha(oracle)?;
    let spec = oracle.init_node(&Value::Int(p))?;
    if ValueKey::new(generated.clone())? == ValueKey::new(spec.clone())? {
        // What α leaves out, such as the places a sequence does not use, must not differ either.
        let hidden = !matches!(N::decode(&spec), Ok(decoded) if decoded == *node);
        return Ok(hidden.then(|| {
            format!("init_node({p}) is not what InitNode({p}) decodes to\nnode: {node:?}")
        }));
    }
    Ok(Some(format!(
        "α of init_node({p}) is not InitNode({p})\nnode: {node:?}\ngenerated: {generated}\ntla-rs: \
         {spec}"
    )))
}
