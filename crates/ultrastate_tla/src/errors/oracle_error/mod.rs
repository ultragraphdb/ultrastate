// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod oracle_error_display;

/// Why the oracle cannot give a value. Values are printed as `tla-rs` prints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OracleError {
    /// The model has no definition of this name at its root module's top level.
    Missing(String),
    /// The definition cannot be applied to values: it is a function definition, a definition
    /// of a standard module, one the configuration replaces, or takes an operator parameter.
    NotApplicable {
        /// The definition.
        definition: String,
        /// What it is.
        reason: String,
    },
    /// The definition takes another number of parameters.
    Arity {
        /// The definition.
        definition: String,
        /// The parameters it takes.
        expected: usize,
        /// The arguments it was given.
        found: usize,
    },
    /// `tla-rs` failed to evaluate the definition on these arguments.
    Evaluation {
        /// The definition.
        definition: String,
        /// The arguments, or the variables of the state, in order.
        arguments: Vec<String>,
        /// `tla-rs`'s message, with where in the module it failed.
        message: String,
    },
    /// An argument of `Step` is not in its set: the node in `Node`, the event in `Event`.
    Outside {
        /// The set.
        set: String,
        /// The argument.
        value: String,
    },
    /// A state holds another number of values than the model has variables.
    StateWidth {
        /// The model's variables.
        expected: usize,
        /// The values of the state.
        found: usize,
    },
    /// A value cannot be built or fingerprinted: `tla-rs`'s message.
    Value(String),
}
