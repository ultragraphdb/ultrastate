// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::OracleError;

impl fmt::Display for OracleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(definition) => write!(f, "the model does not define {definition}"),
            Self::NotApplicable { definition, reason } => {
                write!(f, "{definition} cannot be applied to values: {reason}")
            }
            Self::Arity {
                definition,
                expected,
                found,
            } => write!(
                f,
                "{definition} takes {expected} arguments and was given {found}"
            ),
            Self::Evaluation {
                definition,
                arguments,
                message,
            } if arguments.is_empty() => write!(f, "{definition} does not evaluate: {message}"),
            Self::Evaluation {
                definition,
                arguments,
                message,
            } => write!(
                f,
                "{definition} does not evaluate on {}: {message}",
                arguments.join(", ")
            ),
            Self::Outside { set, value } => write!(f, "{value} is not in {set}"),
            Self::StateWidth { expected, found } => write!(
                f,
                "a state of {found} values, where the model has {expected} variables"
            ),
            Self::Value(message) => write!(f, "the value cannot be built: {message}"),
        }
    }
}

impl std::error::Error for OracleError {}
