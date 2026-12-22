// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::Refusal;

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
            Self::ImpureOperator(name) => write!(
                f,
                "the standard operator {name}, which is not a pure, deterministic function"
            ),
            Self::UnsupportedType(what) => write!(f, "no TLA-core type for {what}"),
            Self::RedefinedBSeq => write!(
                f,
                "a BSeq other than BoundedSeq's BSeq(S, n) == UNION {{[1..k -> S] : k \\in 0..n}}"
            ),
            Self::ReplacedBSeq(line) => write!(
                f,
                "BSeq, which the configuration replaces: {line}; TLA-core reads BoundedSeq's only"
            ),
            Self::SeqCapacity(capacity) => write!(
                f,
                "the capacity {capacity} of BSeq, which is not a constant non-negative integer"
            ),
            Self::ClusterShape(what) => write!(f, "not a TLA-core cluster: {what}"),
            Self::MachineShape(what) => write!(f, "not a single machine: {what}"),
        }
    }
}
