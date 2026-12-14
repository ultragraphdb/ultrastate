// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 4cd9cfdb21932341c40723978f341502b4293fee3684cc3439a68783e5a2329c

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
}

impl CheckMode {
    /// The mode named `name`: `plain`, `steps` or `edges`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "plain" => Some(Self::Plain),
            "steps" => Some(Self::Steps),
            "edges" => Some(Self::Edges),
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
        }
    }
}
