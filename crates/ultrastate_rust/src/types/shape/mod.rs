// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod of_message;
mod refusals;
mod validate;

use std::collections::BTreeMap;

use crate::{AstTerm, Binder, PrintedInductive, PrintedRecord, PrintedSpec, RustGenError};

pub use refusals::{is_named_rocq_function, NAMED_ROCQ_FUNCTIONS};

/// Validated core structure extracted from a [`PrintedSpec`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreShape {
    constants: PrintedRecord,
    node: PrintedRecord,
    event: PrintedInductive,
    message: Option<PrintedInductive>,
    node_out_ctor: String,
    out_elem_type: String,
    is_cluster: bool,
    event_map: BTreeMap<String, String>,
    init_param: Option<Binder>,
    init_body: AstTerm,
    step_node_param: String,
    step_event_param: String,
    step_body: AstTerm,
    uses_constants_param: bool,
}

impl CoreShape {
    /// Validates all required core items, `of_message` (for clusters), and all 11 unsupported
    /// Rocq construct refusals.
    ///
    /// # Errors
    /// Returns [`RustGenError`] at the first missing item, extra parameter/field, or unsupported
    /// Rocq construct.
    pub fn validate(spec: &PrintedSpec) -> Result<Self, RustGenError> {
        validate::validate_shape(spec)
    }

    /// The `Constants` record/class definition.
    #[must_use]
    pub const fn constants(&self) -> &PrintedRecord {
        &self.constants
    }

    /// The `Node` record definition.
    #[must_use]
    pub const fn node(&self) -> &PrintedRecord {
        &self.node
    }

    /// The `Event` inductive definition.
    #[must_use]
    pub const fn event(&self) -> &PrintedInductive {
        &self.event
    }

    /// The `Message` inductive definition (present for cluster specifications).
    #[must_use]
    pub const fn message(&self) -> Option<&PrintedInductive> {
        self.message.as_ref()
    }

    /// Constructor name of `NodeOut` (e.g. `mkOut`).
    #[must_use]
    pub fn node_out_ctor(&self) -> &str {
        &self.node_out_ctor
    }

    /// Short type name of `T` in `NodeOut.out : list T`.
    #[must_use]
    pub fn out_elem_type(&self) -> &str {
        &self.out_elem_type
    }

    /// Whether the specification uses `LocalEventOK` + `MessageOK` + `of_message`.
    #[must_use]
    pub const fn is_cluster(&self) -> bool {
        self.is_cluster
    }

    /// Maps each `Message` constructor name to its `Event` arrival constructor name via
    /// `of_message`.
    #[must_use]
    pub const fn event_map(&self) -> &BTreeMap<String, String> {
        &self.event_map
    }

    /// Optional `Z` parameter of `InitNode` (e.g. `p : Z` for clusters).
    #[must_use]
    pub const fn init_param(&self) -> Option<&Binder> {
        self.init_param.as_ref()
    }

    /// Body of `InitNode` after peeling optional `C` and `p` binders.
    #[must_use]
    pub const fn init_body(&self) -> &AstTerm {
        &self.init_body
    }

    /// Name of `Step`'s `Node` parameter.
    #[must_use]
    pub fn step_node_param(&self) -> &str {
        &self.step_node_param
    }

    /// Name of `Step`'s `Event` parameter.
    #[must_use]
    pub fn step_event_param(&self) -> &str {
        &self.step_event_param
    }

    /// Body of `Step` after peeling optional `C`, `s`, and `e` binders.
    #[must_use]
    pub const fn step_body(&self) -> &AstTerm {
        &self.step_body
    }

    /// Whether `Step` takes a leading `{C : Constants}` parameter.
    #[must_use]
    pub const fn uses_constants_param(&self) -> bool {
        self.uses_constants_param
    }
}
