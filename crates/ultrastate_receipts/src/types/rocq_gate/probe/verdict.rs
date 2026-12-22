// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

/// What `Print Assumptions` says of a proof when a name closes no axiom.
const CLOSED: &str = "Closed under the global context";
/// The line above the axioms.
const AXIOMS: &str = "Axioms:";

/// What a probe printed of what it states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::types::rocq_gate) enum Verdict {
    /// It rests on no axiom or on listed ones alone. The number is the one the probe counted.
    Closed(Option<u64>),
    /// It rests on these, which are not listed: axioms, unfinished proofs, and definitions whose
    /// check was turned off, each as Rocq prints it up to its type.
    Open(Vec<String>),
    /// The output is none that a probe prints.
    Unreadable,
}

impl Verdict {
    /// The verdict in the `output` of a probe, where proofs may rest on the axioms `listed`, by
    /// their full names. The output is that of one `Print Assumptions` and, after it, of one
    /// `Eval` where the probe counts.
    pub(in crate::types::rocq_gate) fn read(output: &str, listed: &BTreeSet<String>) -> Self {
        let (text, count) = match output.split_once("\n     = ") {
            Some((text, value)) => {
                let digits = value.split_whitespace().next().unwrap_or_default();
                let Ok(count) = digits.parse() else {
                    return Self::Unreadable;
                };
                (text, Some(count))
            }
            None => (output, None),
        };
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let first = lines.next();
        if first == Some(CLOSED) && lines.next().is_none() {
            return Self::Closed(count);
        }
        if first != Some(AXIOMS) {
            return Self::Unreadable;
        }
        // The type of an axiom goes on in indented lines.
        let names = lines.filter(|line| !line.starts_with(char::is_whitespace));
        let axioms: Vec<String> = names.map(named).collect();
        if axioms.is_empty() {
            return Self::Unreadable;
        }
        let open: Vec<String> = axioms
            .into_iter()
            .filter(|axiom| !listed.contains(axiom))
            .collect();
        if open.is_empty() {
            Self::Closed(count)
        } else {
            Self::Open(open)
        }
    }
}

/// The name in a line `<name> : <type>`, or `<name> :` with the type below; any other line whole.
fn named(line: &str) -> String {
    match line.split_once(' ') {
        Some((name, rest)) if rest.starts_with(':') => name.to_owned(),
        _ => line.trim_end().to_owned(),
    }
}

/// The names that the text of `rocq-axioms.txt` lists, one a line; a `#` begins a comment.
pub(in crate::types::rocq_gate) fn listed(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.split('#').next())
        .map(|line| line.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}
