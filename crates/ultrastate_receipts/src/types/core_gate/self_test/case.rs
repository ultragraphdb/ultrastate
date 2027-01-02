// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Planted-error table for `CoreGate::self_test`, matching `conformance/refused/rust.txt`.

use crate::Caps;

/// An error that the core gate must refuse, planted over the clean `lease` fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreCase {
    name: &'static str,
    claim: &'static str,
    outcome: &'static str,
    why: &'static str,
    caps: Option<Caps>,
}

/// The planted errors in `conformance/fixtures/core/`, one for each line of
/// `conformance/refused/rust.txt`.
pub const CORE_CASES: [CoreCase; 11] = [
    CoreCase::new(
        "admitted-lemma",
        "Step_closed",
        "open",
        "Proof.Step_closed.Step_closed",
    ),
    CoreCase::new(
        "extra-field-read",
        "reads",
        "refused",
        "outside Step_reads_Tick",
    ),
    CoreCase::new(
        "library-edge-mismatch",
        "Lib",
        "refused",
        "Lib.v failed to compile: refused: Unable to unify",
    ),
    CoreCase::new(
        "missing-cover-case",
        "Cover_Release",
        "refused",
        "Cover_Release.v failed to compile: refused: Unable to unify",
    ),
    CoreCase::new(
        "omitted-second-filling",
        "Cover_Release",
        "refused",
        "Cover_Release.v failed to compile: refused: Unable to unify",
    ),
    CoreCase::new(
        "second-instance",
        "core",
        "cannot run",
        "second `instance` line",
    ),
    CoreCase::new(
        "tampered-manifest",
        "manifest",
        "refused",
        "forbidden dependency",
    ),
    CoreCase::new(
        "tampered-rust-arm",
        "Cases_Release",
        "refused",
        "Cases_Release.v failed to compile: refused: Unable to unify",
    ),
    CoreCase::new(
        "unlisted-axiom",
        "Step_index",
        "open",
        "Proof.Step_index.the_index_holds",
    ),
    CoreCase::new(
        "violated-assumptions",
        "Assumptions",
        "refused",
        "incomplete proof",
    ),
    CoreCase::new(
        "weaker-hand-lemma",
        "Step_reads_Release",
        "refused",
        "\"Step_reads_Release.Step_reads_Release\" has type",
    ),
];

impl CoreCase {
    const fn new(
        name: &'static str,
        claim: &'static str,
        outcome: &'static str,
        why: &'static str,
    ) -> Self {
        Self {
            name,
            claim,
            outcome,
            why,
            caps: None,
        }
    }

    /// The case's name, matching its folder under `conformance/fixtures/core/`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The claim that must fail for this case.
    #[must_use]
    pub const fn claim(&self) -> &'static str {
        self.claim
    }

    /// The expected outcome label (`refused`, `open`, `memory cap`, `time cap`, `not tried`, or
    /// `cannot run`).
    #[must_use]
    pub const fn expected(&self) -> &'static str {
        self.outcome
    }

    /// The diagnostic substring that pins the failure to this case's planted defect.
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.why
    }

    /// Optional per-case resource caps overriding the gate's defaults.
    #[must_use]
    pub const fn own_caps(&self) -> Option<Caps> {
        self.caps
    }
}
