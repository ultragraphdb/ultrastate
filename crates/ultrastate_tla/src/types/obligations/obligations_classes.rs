// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::{Obligations, internal};
use crate::types::arm_evaluator::ArmEvaluator;
use crate::types::representatives::Representatives;
use crate::utils::search::search;
use crate::{ArmClasses, ClassOutcome, ObligationError};

impl<'m> Obligations<'m> {
    /// The classes of arm `index`, when the obligations abstract its calls; `None` when they
    /// check it jointly, and [`Obligations::visit_pairs`] covers every value it reads.
    ///
    /// # Errors
    /// - the error of [`Obligations::check_arm`] for an arm that fits neither check;
    /// - [`ObligationError::Internal`] for an arm that keeps only a part of a field that no
    ///   expression outside its calls reads, or on an inconsistency of the check.
    pub fn classes(&self, index: usize) -> Result<Option<ArmClasses<'_, 'm>>, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        if plan.events.size() == 0 {
            return Ok(None);
        }
        let Some((representatives, _)) = self.represented(index)? else {
            return Ok(None);
        };
        let (defs, calls, _) = self.calls(index)?;
        let evaluator = self.rewritten(index, &defs)?;
        let (_, rewritten) = self.rewritten_arm(&evaluator, index, &defs)?;
        let events: Vec<Value> = (0..plan.events.size())
            .filter_map(|event| plan.events.get(event))
            .collect();
        let free = usize::try_from(self.nodes(&representatives.free))
            .map_err(|_| internal(format!("the arm {} has too many nodes", arm.tag())))?;
        let mut outcomes = Vec::new();
        for (node, _) in &representatives.nodes {
            for at in 0..free {
                let nodes = self.class_nodes(&representatives, *node, at as u128)?;
                let values = self.call_values(&calls, *node, &representatives)?;
                for event in &events {
                    outcomes.push(self.outcome(&rewritten, &nodes, &values, event)?);
                }
            }
        }
        let classes = representatives.nodes.iter().enumerate();
        Ok(Some(ArmClasses {
            obligations: self,
            classes: classes.map(|(i, (_, class))| (class.clone(), i)).collect(),
            calls,
            representatives,
            free,
            events,
            outcomes,
        }))
    }

    /// The fields of two nodes of the class the node at `node` represents, the fields read only
    /// outside the calls at the digits of `free`: every field not read outside the calls is at
    /// its first value in one and at its other value in the other.
    fn class_nodes(
        &self,
        representatives: &Representatives,
        node: u128,
        free: u128,
    ) -> Result<[Vec<Value>; 2], ObligationError> {
        let parts: [(&[usize], u128); 2] = [
            (&representatives.called, node),
            (&representatives.free, free),
        ];
        let full = self.values_of(&self.base, &parts)?;
        let read =
            |at: &usize| representatives.shared.contains(at) || representatives.free.contains(at);
        Ok([&self.base, &self.others].map(|rest| {
            (full.iter().zip(rest).enumerate())
                .map(|(at, (full, rest))| if read(&at) { full } else { rest }.clone())
                .collect()
        }))
    }

    /// The values `calls` take on the node at `node` of `representatives`.
    fn call_values(
        &self,
        calls: &[ArmEvaluator],
        node: u128,
        representatives: &Representatives,
    ) -> Result<Vec<Value>, ObligationError> {
        let node = self.node(&representatives.called, node)?;
        calls
            .iter()
            .map(|call| call.eval(&call.bind(&node, &[]), None).map_err(internal))
            .collect()
    }

    /// What `arm`, its calls taking `values`, gives on both of `nodes` at `event`.
    fn outcome(
        &self,
        arm: &ArmEvaluator,
        nodes: &[Vec<Value>; 2],
        values: &[Value],
        event: &Value,
    ) -> Result<ClassOutcome, ObligationError> {
        let eval = |node: &Vec<Value>| {
            let frames = arm.bind(&self.record(node.clone()), values);
            arm.eval(&frames, Some(event)).map_err(internal)
        };
        let [first, other] = nodes;
        let (result, again) = (eval(first)?, eval(other)?);
        let part = |value: &Value, name: &str| {
            (value.field(Symbol::intern(name)))
                .map_err(|_| internal(format!("no {name} in {value}")))
        };
        let same = |a: &Value, b: &Value| a.equals(b).unwrap_or(false);
        if !same(&part(&result, "out")?, &part(&again, "out")?) {
            return Err(internal(format!(
                "the messages of {event} depend on an unread field"
            )));
        }
        let (next, next_again) = (part(&result, "node")?, part(&again, "node")?);
        let mut kept = Vec::with_capacity(self.fields.len());
        for ((name, _), (a, b)) in self.fields.iter().zip(first.iter().zip(other)) {
            let name = name.as_str();
            let (to, to_again) = (part(&next, name)?, part(&next_again, name)?);
            // A field read has one value in both nodes: what the step gives is what it writes.
            kept.push(!same(&to, &to_again));
            if !same(&to, &to_again) && !(same(&to, a) && same(&to_again, b)) {
                return Err(internal(format!("{event} keeps a part of {name} alone")));
            }
        }
        Ok(ClassOutcome::new(result, kept))
    }
}

impl ArmClasses<'_, '_> {
    /// Passes `visit` each node that varies the fields the arm reads over every value, the
    /// other fields at their first values, then at the other values of
    /// [`Obligations::visit_pairs`], with the position among the outcomes of the node's first:
    /// the outcome of event `i` is `i` further. It stops at the least node on which `visit`
    /// returns a failure, whatever the threads, which are those of the obligations' settings.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub fn visit<F, V>(&self, visit: V) -> Result<Option<F>, ObligationError>
    where
        F: Send,
        V: Fn(&Value, usize) -> Option<F> + Sync,
    {
        let (all, reps) = (self.obligations, &self.representatives);
        let count = u64::try_from(all.nodes(&reps.called))
            .map_err(|_| internal("an arm has too many nodes".to_owned()))?;
        let at_node = |at: u64| -> Result<Option<F>, ObligationError> {
            let called = u128::from(at);
            let class = all.class_of(&self.calls, &reps.shared, &all.node(&reps.called, called)?);
            let class =
                (self.classes.get(&class)).ok_or_else(|| internal("no class".to_owned()))?;
            for fill in self.fills() {
                for free in 0..self.free {
                    let parts: [(&[usize], u128); 2] =
                        [(&reps.called, called), (&reps.free, free as u128)];
                    let node = all.record(all.values_of(fill, &parts)?);
                    let first = (class * self.free + free) * self.events.len();
                    if let Some(failure) = visit(&node, first) {
                        return Ok(Some(failure));
                    }
                }
            }
            Ok(None)
        };
        let found = search(
            count,
            all.settings.threads(),
            || (),
            |(), at| at_node(at).transpose(),
        );
        found.failure.map(|(_, stop)| stop).transpose()
    }

    /// The pairs of node and event [`ArmClasses::visit`] covers.
    #[must_use]
    pub fn pairs(&self) -> u128 {
        let called = self.obligations.nodes(&self.representatives.called);
        let nodes = called.saturating_mul(self.free as u128);
        nodes.saturating_mul((self.events.len() * self.fills().len()) as u128)
    }

    /// The values of the fields the arm does not read: the first, and the others if one differs.
    fn fills(&self) -> Vec<&[Value]> {
        let reps = &self.representatives;
        let read: Vec<usize> = (reps.called.iter().chain(&reps.free)).copied().collect();
        let mut fills: Vec<&[Value]> = vec![&self.obligations.base];
        if self.obligations.others_vary(&read) {
            fills.push(&self.obligations.others);
        }
        fills
    }
}
