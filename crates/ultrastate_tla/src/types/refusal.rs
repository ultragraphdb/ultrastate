// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// A construct `TLA-core` refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The specification lacks a definition `TLA-core` requires, such as `Step` or `Node`.
    MissingDefinition(String),
    /// A domain without both bounds, as written: `Nat`, `Int`, `STRING`, `Seq(S)`.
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
    /// A set whose type `TLA-core` cannot give, as the definition or construct that writes it.
    UnsupportedType(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingDefinition(name) => write!(f, "TLA-core requires the definition {name}"),
            Self::UnboundedDomain(domain) => write!(f, "the domain {domain} has no upper bound"),
            Self::UnboundedField { field, domain } => {
                write!(
                    f,
                    "the field {field} ranges over {domain}, which has no upper bound"
                )
            }
            Self::UntypedVariable(name) => {
                write!(
                    f,
                    "the type invariant gives the variable {name} no finite type"
                )
            }
            Self::DuplicateTag(tag) => write!(f, "two record sets carry the tag \"{tag}\""),
            Self::StateVariable(name) => {
                write!(
                    f,
                    "the state variable {name} in a node specification; its step is a pure operator"
                )
            }
            Self::Primed => write!(f, "a primed expression or UNCHANGED"),
            Self::Enabled => write!(f, "ENABLED"),
            Self::Temporal(operator) => write!(f, "the temporal operator {operator}"),
            Self::Recursion(name) => write!(f, "the definition {name} reaches itself"),
            Self::UnboundedQuantifier => write!(f, "a quantifier without a set"),
            Self::UnboundedChoose => write!(f, "CHOOSE without a set"),
            Self::OperatorParameter => write!(f, "an operator passed as an argument"),
            Self::UnsupportedOperator(name) => write!(f, "the operator {name}"),
            Self::UnsupportedType(what) => write!(f, "no TLA-core type for {what}"),
        }
    }
}
