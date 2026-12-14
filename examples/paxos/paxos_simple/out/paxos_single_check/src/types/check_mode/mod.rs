// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 06:26:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 5f58f20cbbf8, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 4efceb73ca60bce4936720474c518ecefbe2e65c45d1440fcf88e3dd667bfabd

//! The type `CheckMode`.

/// What a run checks while it explores the cluster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckMode {
    /// The exploration alone, with the invariants the core translates.
    Plain,
    /// Step agreement: each distinct pair of node and event applied, against `Step`.
    Steps,
    /// Successor sets: each expanded state's successors, against `Next`.
    Edges,
    /// Step agreement on each pair the obligations admit, without an exploration.
    ObligationSteps,
    /// α on its own, without an exploration: equality with `InitNode`, and injectivity over
    /// every value of each type of at most 2^16 values.
    Alpha,
}

impl CheckMode {
    /// The mode named `name`: `plain`, `steps`, `edges`, `obligation_steps` or `alpha`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "steps" => Some(Self::Steps),
            "edges" => Some(Self::Edges),
            "obligation_steps" => Some(Self::ObligationSteps),
            "alpha" => Some(Self::Alpha),
            _ => None,
        }
    }

    /// The mode's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Steps => "steps",
            Self::Edges => "edges",
            Self::ObligationSteps => "obligation_steps",
            Self::Alpha => "alpha",
        }
    }
}
