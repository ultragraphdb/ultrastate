// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod refusal_display;

/// A construct `TLA-core` refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The specification lacks a definition `TLA-core` requires, such as `Step` or `Node`.
    MissingDefinition(String),
    /// A domain without both bounds, as written: `Nat`, `Int`, `Real`, `Infinity`, `Any`,
    /// `STRING`, `Seq(S)`.
    UnboundedDomain(String),
    /// A record field whose domain has no upper bound: the field and its domain as written.
    UnboundedField {
        /// The field.
        field: String,
        /// Its domain.
        domain: String,
    },
    /// A state variable the type invariant gives no finite type.
    UntypedVariable(String),
    /// Two record sets of one union carry the same tag.
    DuplicateTag(String),
    /// A state variable in a node specification, whose step is a pure operator.
    StateVariable(String),
    /// A primed expression, or `UNCHANGED`, where `TLA-core` admits none.
    Primed,
    /// `ENABLED`.
    Enabled,
    /// A temporal operator or formula: `[]`, `<>`, `~>`, `-+->`, `\cdot`, `[A]_v`, `<<A>>_v`, `WF`, `SF`.
    Temporal(String),
    /// A definition that reaches itself.
    Recursion(String),
    /// `\A x : P` or `\E x : P` without a set.
    UnboundedQuantifier,
    /// `CHOOSE x : P` without a set.
    UnboundedChoose,
    /// An operator passed as an argument, or applied through a parameter.
    OperatorParameter,
    /// An operator `TLA-core` does not admit, by name.
    UnsupportedOperator(String),
    /// A standard operator whose value is not a function of its arguments, by name: it reads
    /// the clock, TLC's registers or the checker's state, picks at random, or prints or writes
    /// files.
    ImpureOperator(String),
    /// A set whose type `TLA-core` cannot give, as the definition or construct that writes it.
    UnsupportedType(String),
    /// A definition `BSeq` other than the one of the library module `BoundedSeq`.
    RedefinedBSeq,
    /// `BSeq` replaced by the model configuration, as the configuration writes it.
    ReplacedBSeq(String),
    /// A capacity of `BSeq(S, n)` that is not a constant non-negative integer, as written.
    SeqCapacity(String),
    /// A cluster specification whose `Init`, `Next` or action differs from the shape `TLA-core`
    /// requires: the construct that differs.
    ClusterShape(String),
    /// A specification of a single machine whose `Init`, `Next` or variables differ from the shape
    /// [`crate::MachineShape`] reads: what differs.
    MachineShape(String),
}
