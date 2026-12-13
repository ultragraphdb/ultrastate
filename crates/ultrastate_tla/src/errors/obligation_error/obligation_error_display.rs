// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::ObligationError;

impl fmt::Display for ObligationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Types(error) => write!(f, "the node types: {error}"),
            Self::StepShape(what) => write!(f, "Step(s, e) must be a CASE over e.tag: {what}"),
            Self::ArmWithoutTag { arm, location } => {
                write!(
                    f,
                    "{location}: arm {arm} of Step does not test e.tag against a string"
                )
            }
            Self::TagRepeated(tag) => write!(f, "two arms of Step test the tag \"{tag}\""),
            Self::TagOutsideEvent(tag) => write!(
                f,
                "an arm of Step tests \"{tag}\", which Event does not hold"
            ),
            Self::TagMissing(tag) => write!(f, "no arm of Step tests the tag \"{tag}\" of Event"),
            Self::Failed(failure) => write!(f, "{failure}"),
            Self::OverBudget {
                arm,
                joint,
                abstracted,
                budget,
                unconfirmed,
            } => {
                write!(f, "the arm {arm} needs {joint} evaluations jointly")?;
                if let Some(abstracted) = abstracted {
                    write!(f, " and {abstracted} abstracted")?;
                }
                write!(f, "; the budget is {budget}")?;
                match unconfirmed {
                    Some(failure) => write!(f, "; unconfirmed: {failure}"),
                    None => Ok(()),
                }
            }
            Self::ReadsIncomplete {
                arm,
                state,
                changed,
                event,
            } => write!(
                f,
                "the arm {arm} reads a field outside its read set: its result differs on\n  s = {state}\n  s = {changed}\n  e = {event}"
            ),
            Self::RewriteDiffers { arm, state, event } => write!(
                f,
                "the arm {arm} with its calls replaced differs from the arm on\n  s = {state}\n  e = {event}"
            ),
            Self::UnknownArm(tag) => write!(f, "no arm of Step tests the tag \"{tag}\""),
            Self::UnknownField(name) => write!(f, "Node has no field {name}"),
        }
    }
}

impl std::error::Error for ObligationError {}
