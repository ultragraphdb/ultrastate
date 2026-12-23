// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A cluster specification with its invariant, read into terms: what every generated file is
//! printed from.

mod cluster;
mod configured;
mod translation_files;
mod translation_machine;
mod translation_read;
mod translation_variables;

pub(crate) use cluster::Cluster;
pub(crate) use translation_read::module_paths;

use std::path::Path;

use crate::RocqError;
use crate::types::invariant::Invariant;
use crate::types::ir::{Set, Term, Ty};
use crate::types::proof_text::{PROOF_TEXT, ProofText};
use crate::types::reader::Value;
use crate::types::schema::Schema;

/// A state variable.
#[derive(Clone, Debug)]
pub(crate) struct Variable {
    pub(crate) name: String,
    pub(crate) ty: Ty,
    /// The variables that stand for the arguments, where it holds a function.
    pub(crate) indices: Vec<String>,
    /// The domain of each argument.
    pub(crate) domains: Vec<Set>,
    /// What it holds at the indices: a set or a value.
    pub(crate) held: Ty,
    /// The value `Init` gives it at the indices.
    pub(crate) initial: Value,
    /// The value the action gives it at the indices; none for the nodes, the network
    /// and the state of a machine.
    pub(crate) update: Option<Value>,
}

/// The translation of a specification and its invariant.
#[derive(Debug)]
pub struct Translation {
    proof: ProofText,
    pub(crate) schema: Schema,
    pub(crate) variables: Vec<Variable>,
    /// The state variable of the nodes, or of the state of a single machine.
    pub(crate) nodes: String,
    /// The network and the nodes' identities; none for a single machine.
    pub(crate) cluster: Option<Cluster>,
    /// The constructors of the local events; those of all events of a single machine.
    pub(crate) local_events: Vec<String>,
    /// What the specification assumes of its constants.
    pub(crate) assumptions: Vec<Term>,
    /// The Rocq names of the properties, in the order of `proof.txt`.
    pub(crate) properties: Vec<String>,
    pub(crate) invariant: Invariant,
    /// Whether `Facts.v` stands beside `proof.txt`.
    has_facts: bool,
    /// The names of the lemmas that files of `hand/` prove.
    by_hand: Vec<String>,
}

impl Translation {
    /// The translation of the specification in `spec/` beside the folder `rocq`, whose
    /// `proof.txt` names the invariant and the properties.
    ///
    /// # Errors
    /// A [`RocqError`] for a file that cannot be read, and for a construct without a rule of
    /// translation, with the place where it stands.
    pub fn read(rocq: &Path) -> Result<Self, RocqError> {
        translation_read::read(rocq, ProofText::read(&rocq.join(PROOF_TEXT))?)
    }

    /// What `proof.txt` says.
    #[must_use]
    pub fn proof(&self) -> &ProofText {
        &self.proof
    }

    /// Whether `Facts.v` states facts of the protocol for the tactic.
    pub(crate) fn has_facts(&self) -> bool {
        self.has_facts
    }

    /// The names of the lemmas that files of `hand/` prove.
    pub(crate) fn by_hand(&self) -> &[String] {
        &self.by_hand
    }

    /// The names and the types of the state variables.
    pub(crate) fn types(&self) -> Vec<(String, Ty)> {
        self.variables
            .iter()
            .map(|variable| (variable.name.clone(), variable.ty.clone()))
            .collect()
    }

    /// The history variables: all but the nodes and the network.
    pub(crate) fn history(&self) -> impl Iterator<Item = &Variable> {
        self.variables
            .iter()
            .filter(|variable| variable.update.is_some())
    }
}
