// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Refusal;

/// The standard definitions that name a set without both bounds.
const UNBOUNDED: [&str; 6] = ["Nat", "Int", "Real", "Seq", "Any", "Infinity"];

/// The standard definitions whose value is not a function of their arguments: they read the
/// clock, TLC's registers or the checker's state, pick at random, or print or write files.
const IMPURE: [&str; 30] = [
    // TLC
    "JavaTime",
    "TLCGet",
    "TLCSet",
    "RandomElement",
    "Print",
    "PrintT",
    // TLCExt
    "TLCGetOrDefault",
    "TLCGetAndSet",
    "Trace",
    "CounterExample",
    "ToTrace",
    "TLCDefer",
    "PickSuccessor",
    "TLCFP",
    "TLCEvalDefinition",
    // Randomization
    "RandomSubset",
    "RandomSetOfSubsets",
    "TestRandomSetOfSubsets",
    // RealTime
    "RTBound",
    "RTnow",
    // Json
    "JsonSerialize",
    "JsonDeserialize",
    "ndJsonSerialize",
    "ndJsonDeserialize",
    // Toolbox
    "_TETrace",
    "_TEPosition",
    // _Possible
    "_Track",
    "_Counts",
    "_CheckName",
    "_PrintCounts",
];

/// Whether the standard definition `name` names a set without both bounds.
pub(crate) fn is_unbounded(name: &str) -> bool {
    UNBOUNDED.contains(&name)
}

/// The refusal of the standard definition `name`, if `TLA-core` refuses it.
pub(crate) fn refusal(name: &str) -> Option<Refusal> {
    if is_unbounded(name) {
        return Some(Refusal::UnboundedDomain(name.to_owned()));
    }
    IMPURE
        .contains(&name)
        .then(|| Refusal::ImpureOperator(name.to_owned()))
}
