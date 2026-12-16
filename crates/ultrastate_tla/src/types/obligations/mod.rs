// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod obligations_abstract;
mod obligations_arms;
mod obligations_check;
mod obligations_classes;
mod obligations_joint;
mod obligations_operator;
mod obligations_pairs;
mod obligations_reads;
mod obligations_represent;
mod obligations_sample;
mod obligations_verdict;

use std::sync::Arc;

use tla_tools_eval::{Evaluator, Value};
use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};
use tla_tools_value::Symbol;

use crate::types::admission::Admission;
use crate::types::arm_plan::ArmPlan;
use crate::types::value_domain::ValueDomain;
use crate::utils::except_guard::guarded;
use crate::utils::tree::children;
use crate::{
    NodeTypes, ObligationError, ObligationSettings, RecordType, Refusal, StepArm, SubsetCheck,
    SubsetError, TlaModel, TlaType,
};

/// The obligations of a node specification's `Step`, checked before generation.
///
/// Each arm of `Step`'s `CASE`, for every type-admitted node `s`, reachable or not, and every
/// event `e` of the arm's tag, must evaluate without error, keep the node in `Node`, and send at
/// most the outbox's capacity of messages, each in `Message`: the `n` of
/// `NodeOut == [node : Node, out : BSeq(Message, n)]`, or one without `NodeOut`. The check varies only the fields
/// of `s` an arm reads, the others fixed, and confirms on random nodes that the fields left
/// out do not change the arm's result. When an arm's joint check exceeds the abstraction
/// limit, each call of a module-level operator with `s` alone is checked on its own, and the
/// arm is checked with those calls replaced by values from their result sets; a failure there,
/// or an operator's own, is confirmed before it is reported. The checks evaluate a copy of the
/// specification in which an `EXCEPT` at a key outside the domain of the function or sequence
/// it updates fails, where `tla-rs` leaves the value unchanged.
pub struct Obligations<'m> {
    model: &'m TlaModel,
    checked: Evaluator,
    settings: ObligationSettings,
    node: RecordType,
    message: TlaType,
    capacity: usize,
    admission: Admission,
    fields: Vec<(Symbol, ValueDomain)>,
    base: Vec<Value>,
    others: Vec<Value>,
    step: DefId,
    arms: Vec<StepArm>,
    plans: Vec<ArmPlan>,
}

impl<'m> Obligations<'m> {
    /// The obligations of the node specification `model` holds, checked with `settings`.
    ///
    /// # Errors
    /// - [`ObligationError::Types`] when the types of `Node`, `Event` or `Message` cannot be
    ///   read or enumerated, or `Node` declares a sentinel;
    /// - [`ObligationError::Subset`] with the first construct of `Step`, or of an operator it
    ///   reaches, outside `TLA-core`;
    /// - [`ObligationError::StepShape`] when `Step(s, e)` is missing or not a `CASE`;
    /// - [`ObligationError::ArmWithoutTag`], [`ObligationError::TagRepeated`],
    ///   [`ObligationError::TagOutsideEvent`] or [`ObligationError::TagMissing`] when the arms'
    ///   tags are not distinct literals covering `Event`.
    pub fn new(model: &'m TlaModel, settings: ObligationSettings) -> Result<Self, ObligationError> {
        let types = NodeTypes::read(model).map_err(ObligationError::Types)?;
        if let Some(sentinel) = types.node().sentinel() {
            let location = model
                .module()
                .definition("Node")
                .map(|def| model.module().definition_location(def));
            let refusal = Refusal::UnsupportedType(format!(
                "Node declares the sentinel {sentinel}: a node is a record of Node's fields"
            ));
            return Err(ObligationError::Types(SubsetError::new(refusal, location)));
        }
        if let Some(refusal) = SubsetCheck::step(model.module()).refusals().first() {
            return Err(ObligationError::Subset(refusal.clone()));
        }
        let node = TlaType::Record(types.node().clone());
        let event = TlaType::Union(types.event().clone());
        let message = TlaType::Union(types.message().clone());
        let admission = Admission::new(model, &[&node, &event, &message]).map_err(types_error)?;
        let mut fields = Vec::new();
        let (mut base, mut others) = (Vec::new(), Vec::new());
        for field in types.node().fields() {
            let domain = ValueDomain::of(field.ty(), &admission).map_err(types_error)?;
            let first = domain
                .get(0)
                .ok_or_else(|| types_error(format!("the field {} has no value", field.name())))?;
            others.push(domain.other().unwrap_or_else(|| first.clone()));
            base.push(first);
            fields.push((Symbol::intern(field.name()), domain));
        }
        let (step, arms, plans) = obligations_arms::read_arms(model, &types, &admission)?;
        Ok(Self {
            model,
            checked: model.evaluator_over(Arc::new(guarded(model.module().spec()))),
            settings,
            node: types.node().clone(),
            message,
            capacity: types.capacity(),
            admission,
            fields,
            base,
            others,
            step,
            arms,
            plans,
        })
    }

    /// The arms of `Step`, in the `CASE`'s order.
    #[must_use]
    pub fn arms(&self) -> &[StepArm] {
        &self.arms
    }

    /// The outbox's capacity: the most messages one step may send.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// The settings the check runs with.
    #[must_use]
    pub fn settings(&self) -> &ObligationSettings {
        &self.settings
    }

    /// The arm at `index` and what its check varies.
    fn arm(&self, index: usize) -> Result<(&StepArm, &ArmPlan), ObligationError> {
        match (self.arms.get(index), self.plans.get(index)) {
            (Some(arm), Some(plan)) => Ok((arm, plan)),
            (None, _) | (_, None) => Err(internal(format!("no arm {}", index + 1))),
        }
    }

    /// The guard and the value of arm `index` of `Step`'s `CASE`.
    fn arm_exprs(&self, index: usize) -> Result<(&'m Expr, &'m Expr), ObligationError> {
        let missing = || internal(format!("arm {} is not part of Step", index + 1));
        let DefBody::Expr(body) = &self.model.module().spec().def(self.step).body else {
            return Err(missing());
        };
        let ExprKind::Case { arms, .. } = &body.kind else {
            return Err(missing());
        };
        arms.get(index)
            .map(|(guard, value)| (guard, value))
            .ok_or_else(missing)
    }

    /// The value of arm `index` in the specification the checks evaluate.
    fn checked_arm(&self, index: usize) -> Result<&Expr, ObligationError> {
        let missing = || internal(format!("arm {} is not part of Step", index + 1));
        let DefBody::Expr(body) = &self.checked.spec().def(self.step).body else {
            return Err(missing());
        };
        let ExprKind::Case { arms, .. } = &body.kind else {
            return Err(missing());
        };
        arms.get(index).map(|(_, value)| value).ok_or_else(missing)
    }

    /// The first part of `Step`'s body in the specification the checks evaluate equal to
    /// `expr`, a part of the body as written, outside every `EXCEPT` or within one.
    fn checked_part(&self, expr: &Expr) -> Result<&Expr, ObligationError> {
        let DefBody::Expr(body) = &self.checked.spec().def(self.step).body else {
            return Err(internal("Step has no body".to_owned()));
        };
        let mut pending = vec![body];
        while let Some(part) = pending.pop() {
            if part == expr {
                return Ok(part);
            }
            pending.extend(children(part).into_iter().rev());
        }
        Err(internal("a call is not part of Step".to_owned()))
    }

    /// The position of the arm `tag`.
    fn arm_position(&self, tag: &str) -> Result<usize, ObligationError> {
        self.arms
            .iter()
            .position(|arm| arm.tag() == tag)
            .ok_or_else(|| ObligationError::UnknownArm(tag.to_owned()))
    }

    /// The number of nodes that vary the fields at the positions `support`.
    fn nodes(&self, support: &[usize]) -> u128 {
        support.iter().fold(1_u128, |size, &field| {
            size.saturating_mul(
                self.fields
                    .get(field)
                    .map_or(1, |(_, domain)| domain.size()),
            )
        })
    }

    /// The node with the fields at the positions `support` set to the mixed-radix digits of
    /// `index`, the first varying fastest, and every other field at its first value.
    fn node(&self, support: &[usize], index: u128) -> Result<Value, ObligationError> {
        self.node_of(&[(support, index)])
    }

    /// The node with, for each `(support, index)` of `parts`, the fields at the positions
    /// `support` set to the mixed-radix digits of `index`, the first varying fastest, and every
    /// other field at its first value.
    fn node_of(&self, parts: &[(&[usize], u128)]) -> Result<Value, ObligationError> {
        self.values_of(&self.base, parts)
            .map(|values| self.record(values))
    }

    /// The values `rest` of the fields, in `Node`'s order, but for those `parts` set, as
    /// [`Obligations::node_of`] describes.
    fn values_of(
        &self,
        rest: &[Value],
        parts: &[(&[usize], u128)],
    ) -> Result<Vec<Value>, ObligationError> {
        let mut values = rest.to_vec();
        for &(support, index) in parts {
            let mut left = index;
            for &field in support {
                let value = self.fields.get(field).and_then(|(_, domain)| {
                    let value = domain.get(left % domain.size())?;
                    left /= domain.size();
                    Some(value)
                });
                match (value, values.get_mut(field)) {
                    (Some(value), Some(slot)) => *slot = value,
                    (None, _) | (_, None) => return Err(internal(format!("no node {index}"))),
                }
            }
        }
        Ok(values)
    }

    /// The node whose fields have `values`, in `Node`'s order.
    fn record(&self, values: Vec<Value>) -> Value {
        Value::record(
            self.fields
                .iter()
                .map(|(name, _)| *name)
                .zip(values)
                .collect(),
        )
    }

    /// The names of the fields at the positions `support`.
    fn field_names(&self, support: &[usize]) -> Vec<String> {
        support
            .iter()
            .filter_map(|&field| self.fields.get(field))
            .map(|(name, _)| name.as_str().to_owned())
            .collect()
    }
}

/// The type error `message` describes.
fn types_error(message: String) -> ObligationError {
    ObligationError::Types(SubsetError::new(Refusal::UnsupportedType(message), None))
}

/// The internal inconsistency `what`.
fn internal(what: String) -> ObligationError {
    ObligationError::Internal(what)
}
