// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use crate::Caps;

/// An error that the gate must refuse, planted in a proof that it accepts without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    name: &'static str,
    base: &'static str,
    removed: Option<&'static str>,
    only: &'static str,
    outcome: &'static str,
    why: &'static str,
    caps: Option<Caps>,
}

/// The base of the errors in a proof and in a specification written in Rocq.
pub(super) const LEASE: &str = "lease";
/// The base of the errors in a translation.
pub(super) const COUNTER: &str = "counter";

/// What a file of cases prints where a case disagrees.
const DISAGREE: &str = "These cases disagree";

/// The errors planted in the fixtures, one for each line of `conformance/refused/rocq.txt`.
pub const CASES: [Case; 21] = [
    Case::compared("reversed-guard", DISAGREE),
    Case::compared("history-not-updated", DISAGREE),
    Case::compared("missing-action", DISAGREE),
    Case::compared("additional-initial-state", "\"init_ok\" has type"),
    Case::compared("property-as-true", DISAGREE),
    Case::compared("number-for-constant", DISAGREE),
    Case::compared("added-assumption", DISAGREE),
    Case::compared("exec-differs", "\"FullIsFull_ok\" has type"),
    Case::compared("older-cases", "an older specification").outcome("not tried"),
    Case::lemma("false-lemma", "refused", ""),
    Case::lemma("admitted-lemma", "open", "Proof.L_Invariant.L_Invariant"),
    Case::lemma(
        "unlisted-axiom",
        "open",
        "Proof.L_Invariant.the_clock_is_right",
    ),
    Case::lemma("memory-cap", "memory cap", "").caps(Caps::new(700, Duration::from_secs(120))),
    Case::lemma("time-cap", "time cap", "").caps(Caps::new(4096, Duration::from_secs(4))),
    Case::theorem("additional-hypothesis", "refused", "stated_OneHolder"),
    Case::theorem("another-property", "refused", "stated_TypeOK"),
    Case::theorem("contradictory-assumptions", "refused", ""),
    Case::theorem("no-step", "refused", ""),
    Case::theorem("no-witness", "not tried", "there is no Witness.v").without("rocq/Witness.v"),
    Case::unread("comparison-left-out", "says `source rocq`, but there is"),
    Case::unread("two-files-of-one-name", "have one name"),
];

impl Case {
    /// An error that the comparison refuses with `why`.
    const fn compared(name: &'static str, why: &'static str) -> Self {
        Self {
            name,
            base: COUNTER,
            removed: None,
            only: "comparison",
            outcome: "refused",
            why,
            caps: None,
        }
    }

    /// An error in the lemma `L_Invariant`.
    const fn lemma(name: &'static str, outcome: &'static str, why: &'static str) -> Self {
        Self {
            only: "L_Invariant",
            base: LEASE,
            outcome,
            ..Self::compared(name, why)
        }
    }

    /// An error in the theorem or in the witness.
    const fn theorem(name: &'static str, outcome: &'static str, why: &'static str) -> Self {
        Self {
            only: "theorem",
            ..Self::lemma(name, outcome, why)
        }
    }

    /// An error for which the gate runs nothing.
    const fn unread(name: &'static str, why: &'static str) -> Self {
        Self::theorem(name, "cannot run", why)
    }

    const fn outcome(self, outcome: &'static str) -> Self {
        Self { outcome, ..self }
    }

    const fn without(self, removed: &'static str) -> Self {
        Self {
            removed: Some(removed),
            ..self
        }
    }

    const fn caps(self, caps: Caps) -> Self {
        Self {
            caps: Some(caps),
            ..self
        }
    }

    /// The case's name, which is that of its folder.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The fixture that the files of the case's folder are laid over.
    #[must_use]
    pub const fn base(&self) -> &'static str {
        self.base
    }

    /// The file of the base that the case lacks.
    #[must_use]
    pub const fn removed(&self) -> Option<&'static str> {
        self.removed
    }

    /// The claim that must fail: a lemma, `theorem` or `comparison`.
    #[must_use]
    pub const fn claim(&self) -> &'static str {
        self.only
    }

    /// How it must fail: the label of an [`Outcome`](crate::Outcome), or `cannot run`.
    #[must_use]
    pub const fn expected(&self) -> &'static str {
        self.outcome
    }

    /// What the report of the failure must hold, so that no other check refuses the case.
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.why
    }

    /// The caps of the case, where they are its own.
    #[must_use]
    pub const fn own_caps(&self) -> Option<Caps> {
        self.caps
    }
}
