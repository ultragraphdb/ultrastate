// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Why a run, or a check of its discoveries, failed.

mod sweep_error_display;

use crate::{Bound, DiscoveryClassification, Receipt};

/// Why a run did not visit every state within its bounds, or why a check
/// of its discoveries failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SweepError {
    /// The run reached a bound with states left unvisited.
    Bounded {
        /// The bound reached.
        bound: Bound,
        /// The counts when the run ended.
        receipt: Receipt,
    },
    /// A complete run of a model that declares fairness and an `eventually`
    /// property found no fair behavior: every behavior loops in a way the
    /// fairness classes rule out, or ends in a terminal state where a class
    /// is enabled. Every `eventually` property would hold vacuously.
    NoFairBehavior {
        /// The counts when the run ended.
        receipt: Receipt,
    },
    /// The model declares fairness and the run uses symmetry. A class per
    /// process is not symmetric, and the check judges a symmetry class by
    /// one of its states, so it could miss a fair counterexample; the
    /// fairness check does not run.
    FairnessUnderSymmetry,
    /// The model of a [`CoveringSearch`](crate::CoveringSearch) has a `sometimes` or an
    /// `eventually` property. The search leaves states out, among them perhaps the only example,
    /// or one that closes the only loop.
    NotCoverable {
        /// The property's name.
        property: &'static str,
    },
    /// The model of a [`CoveringSearch`](crate::CoveringSearch) declares fairness, which speaks of
    /// loops the search does not keep.
    FairnessUnderCovering,
    /// The outcome was asked of a run not joined yet.
    Running,
    /// A thread of the run panicked, most likely in the model's code. Only
    /// a panic that unwinds is reported so; under `panic = "abort"`, as in
    /// the workspace's release profile, a panic aborts the process.
    Panicked {
        /// The panic's message, where it was a string.
        message: String,
    },
    /// A path of action indices did not replay: the model's initial states,
    /// actions or next states differ between calls with the same arguments.
    Replay {
        /// What did not replay.
        message: String,
    },
    /// A property has a discovery where none was expected: a counterexample
    /// to an `always` or `eventually` property, or an example of a
    /// `sometimes` property asserted to have none.
    Discovered {
        /// The property's name.
        property: &'static str,
        /// Whether the discovery is an example or a counterexample.
        classification: DiscoveryClassification,
        /// The path to the discovery, written out with its last state.
        path: String,
    },
    /// A complete run found no example of a property.
    NotDiscovered {
        /// The property's name.
        property: &'static str,
    },
    /// The model has no property of this name.
    UnknownProperty {
        /// The name asked for.
        property: &'static str,
    },
    /// The actions given do not lead to a discovery of the property,
    /// although the run found one.
    InvalidDiscovery {
        /// The property's name.
        property: &'static str,
        /// Why the actions given are no discovery, where known.
        reason: String,
        /// The actions of the discovery the run found.
        found: String,
    },
}

impl std::error::Error for SweepError {}
