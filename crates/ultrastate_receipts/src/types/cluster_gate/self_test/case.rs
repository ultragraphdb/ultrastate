// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Planted-error table for `ClusterGate` self-tests, matching `conformance/refused/cluster.txt`.

use crate::Caps;

/// Which `ClusterGate` self-test command executes a [`ClusterCase`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClusterCaseKind {
    /// Verified by `gate --covering --self-test`.
    Covering,
    /// Verified by `gate --states --self-test`.
    States,
    /// Verified by `gate --cluster --self-test`.
    Cluster,
}

/// Clean base fixture folders under `conformance/fixtures/cluster/`.
pub(super) const BASES: [&str; 4] = [
    "paxos_multi",
    "paxos_single",
    "states-paxos_single",
    "still-computed",
];

/// Clean covering base fixture folders run by `gate --covering --self-test`.
pub(super) const COVERING_BASES: [&str; 3] = ["paxos_single", "paxos_multi", "still-computed"];

/// Clean states base fixture folder run by `gate --states --self-test`.
pub(super) const STATES_BASE: &str = "states-paxos_single";

/// An error that the cluster gate must refuse, planted over one of [`BASES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClusterCase {
    name: &'static str,
    kind: ClusterCaseKind,
    base: &'static str,
    claim: &'static str,
    outcome: &'static str,
    why: &'static str,
    caps: Option<Caps>,
}

/// The planted errors in `conformance/fixtures/cluster/`, one for each line of
/// `conformance/refused/cluster.txt`.
pub const CLUSTER_CASES: [ClusterCase; 26] = [
    ClusterCase::new(
        "admitted-covering-lemma",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Consistent_covered",
        "open",
        "Proof.Covered_Consistent.Consistent_covered",
    ),
    ClusterCase::new(
        "admitted-states-lemma",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "open",
        "Proof.States_1.states_agree",
    ),
    ClusterCase::new(
        "covers-without-history",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Covers",
        "refused",
        "Unable to unify",
    ),
    ClusterCase::new(
        "extra-states-file",
        ClusterCaseKind::States,
        "states-paxos_single",
        "states",
        "refused",
        "unexpected extra Rocq file `Extra.v`",
    ),
    ClusterCase::new(
        "extra-successor",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "refused",
        "Extra",
    ),
    ClusterCase::new(
        "history-reads-network",
        ClusterCaseKind::Covering,
        "still-computed",
        "Next_covers",
        "refused",
        "Next.v failed to compile",
    ),
    ClusterCase::new(
        "missing-states-file",
        ClusterCaseKind::States,
        "states-paxos_single",
        "states",
        "refused",
        "missing `States_2.v`",
    ),
    ClusterCase::new(
        "missing-still-line",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Still",
        "refused",
        "missing `still` line",
    ),
    ClusterCase::new(
        "missing-successor",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "refused",
        "Missing",
    ),
    ClusterCase::new(
        "next-covers-without-still",
        ClusterCaseKind::Covering,
        "still-computed",
        "Next_covers",
        "refused",
        "Next.v failed to compile",
    ),
    ClusterCase::new(
        "property-asks-message",
        ClusterCaseKind::Covering,
        "paxos_single",
        "HasMessage_covered",
        "refused",
        "Covered_HasMessage.v failed to compile",
    ),
    ClusterCase::new(
        "stale-core-receipt",
        ClusterCaseKind::Cluster,
        "still-computed",
        "cluster",
        "cannot run",
        "sibling `core.receipt.md` is stale",
    ),
    ClusterCase::new(
        "state-not-still",
        ClusterCaseKind::States,
        "still-computed",
        "States_1",
        "refused",
        "NotStill",
    ),
    ClusterCase::new(
        "state-outside-domain",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "refused",
        "Outside",
    ),
    ClusterCase::new(
        "states-txt-count-mismatch",
        ClusterCaseKind::States,
        "states-paxos_single",
        "states",
        "refused",
        "summed States_*.v steps",
    ),
    ClusterCase::new(
        "still-from-invariant",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Still",
        "refused",
        "still invariant SynodInv",
    ),
    ClusterCase::new(
        "still-says-less",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Still",
        "refused",
        "has type",
    ),
    ClusterCase::new(
        "sweep-count-mismatch",
        ClusterCaseKind::States,
        "states-paxos_single",
        "states",
        "refused",
        "sweep.txt count",
    ),
    ClusterCase::new(
        "text-missing-property",
        ClusterCaseKind::States,
        "states-paxos_single",
        "Text",
        "refused",
        "Unable to unify",
    ),
    ClusterCase::new(
        "unlisted-covering-axiom",
        ClusterCaseKind::Covering,
        "paxos_single",
        "Consistent_covered",
        "open",
        "bad_covering_axiom",
    ),
    ClusterCase::new(
        "unlisted-states-axiom",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "open",
        "bad_states_axiom",
    ),
    ClusterCase::new(
        "unproved-covered-claim",
        ClusterCaseKind::Cluster,
        "still-computed",
        "crosscheck",
        "refused",
        "HeardOfFull",
    ),
    ClusterCase::new(
        "unseen-state-read-back",
        ClusterCaseKind::Cluster,
        "still-computed",
        "read",
        "refused",
        "unseen state",
    ),
    ClusterCase::new(
        "violated-property",
        ClusterCaseKind::States,
        "states-paxos_single",
        "states",
        "refused",
        "violated property: Consistent",
    ),
    ClusterCase::new(
        "wrong-lemma-count",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "refused",
        "Rocq computes",
    ),
    ClusterCase::new(
        "wrong-property-truth",
        ClusterCaseKind::States,
        "states-paxos_single",
        "States_1",
        "refused",
        "Property",
    ),
];

impl ClusterCase {
    const fn new(
        name: &'static str,
        kind: ClusterCaseKind,
        base: &'static str,
        claim: &'static str,
        outcome: &'static str,
        why: &'static str,
    ) -> Self {
        Self {
            name,
            kind,
            base,
            claim,
            outcome,
            why,
            caps: None,
        }
    }

    /// The case's name, matching its folder under `conformance/fixtures/cluster/`.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Which `ClusterGate` self-test command runs this case.
    #[must_use]
    pub const fn kind(&self) -> ClusterCaseKind {
        self.kind
    }

    /// The clean base fixture folder this overlay is laid over.
    #[must_use]
    pub const fn base(&self) -> &'static str {
        self.base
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
