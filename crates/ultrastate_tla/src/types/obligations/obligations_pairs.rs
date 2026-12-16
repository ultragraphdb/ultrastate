// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::{Obligations, internal};
use crate::types::abstract_outcome::AbstractOutcome;
use crate::types::arm_plan::ArmPlan;
use crate::types::representatives::Representatives;
use crate::types::sampler::Sampler;
use crate::utils::search::search;
use crate::{AdmittedPair, ArmPairs, ObligationError, PairKind, PairVisit};

/// The most events of an arm a visit builds at once, for all its nodes.
const SHARED_EVENTS: u128 = 1 << 16;

/// What a search over pairs found: a failure of the visitor, or an inconsistency of the check.
type Stop<F> = Result<F, ObligationError>;

impl Obligations<'_> {
    /// Passes `visit` each pair of node and event on which the obligations evaluate an arm of
    /// `Step`, arm by arm in `Step`'s order, and stops at the first pair on which `visit`
    /// returns a failure. An arm's pairs come in four kinds ([`PairKind`]):
    /// - those of its joint check, every value of the fields it reads, the other fields at
    ///   their first values, times every event of its tag, when the obligations check it
    ///   jointly;
    /// - the same pairs with the other fields at second values, each of which differs from the
    ///   first in every part that has two values. A step that keeps a part of such a field and
    ///   one that writes a value to it differ on one of the two pairs;
    /// - those of its representatives when the obligations abstract its calls, which evaluate
    ///   no node: for each tuple of values that the calls, and the fields read both in a call and
    ///   outside, take on some node, the least such node in the joint check's order, every value
    ///   of the fields the arm reads only outside the calls, times every event. Where those fields and the calls' share none, each class of the
    ///   abstracted check that some node realizes has one pair; a tuple of values from the
    ///   result sets that no node gives has none;
    /// - those of the check of its read set: each random whole node and its copy with the
    ///   fields the arm does not read drawn again, with the event drawn for them.
    ///
    /// The pairs are those of the settings the obligations hold, and the visit changes neither
    /// the check's verdicts nor its counts. `visit` runs on the settings' threads; within an
    /// arm's kind, the failure reported is the one at the least pair in the order above, so it
    /// does not depend on the schedule. No pair is kept: memory stays bounded by the
    /// representatives of an abstracted arm.
    ///
    /// # Errors
    /// - the error of [`Obligations::check_arm`] for an arm that fits neither the joint nor the
    ///   abstracted check;
    /// - [`ObligationError::Internal`] on an inconsistency of the check.
    pub fn visit_pairs<F, V>(&self, visit: V) -> Result<PairVisit<F>, ObligationError>
    where
        F: Send,
        V: Fn(&AdmittedPair<'_>) -> Option<F> + Sync,
    {
        self.visit_pairs_by(|| (), |(), pair| visit(pair))
    }

    /// The visit of [`Obligations::visit_pairs`], with a value of `worker` for `visit` to keep
    /// what it works out from pair to pair: each thread makes its own for each arm and kind.
    ///
    /// Except among random nodes, a thread passes all the pairs of a node in a row, with one
    /// [`Value`] for the node, and an arm's event is one [`Value`] for all its nodes, unless the
    /// arm has more than 2^16 events.
    ///
    /// # Errors
    /// The errors of [`Obligations::visit_pairs`].
    pub fn visit_pairs_by<W, F, I, V>(
        &self,
        worker: I,
        visit: V,
    ) -> Result<PairVisit<F>, ObligationError>
    where
        W: Send,
        F: Send,
        I: Fn() -> W + Sync,
        V: Fn(&mut W, &AdmittedPair<'_>) -> Option<F> + Sync,
    {
        let visitor = (worker, visit);
        let mut arms = Vec::with_capacity(self.arms.len());
        for index in 0..self.arms.len() {
            let (pairs, failure) = self.visit_arm(index, &visitor)?;
            arms.push(pairs);
            if failure.is_some() {
                return Ok(PairVisit::new(arms, failure));
            }
        }
        Ok(PairVisit::new(arms, None))
    }

    /// The pairs of arm `index`, passed to `visit`, and the first failure it returned.
    fn visit_arm<W, F, I, V>(
        &self,
        index: usize,
        visit: &(I, V),
    ) -> Result<(ArmPairs, Option<F>), ObligationError>
    where
        W: Send,
        F: Send,
        I: Fn() -> W + Sync,
        V: Fn(&mut W, &AdmittedPair<'_>) -> Option<F> + Sync,
    {
        let (arm, plan) = self.arm(index)?;
        if plan.events.size() == 0 {
            return Ok((ArmPairs::new(arm.tag(), 0, 0, 0, 0), None));
        }
        let sampled = self.settings.samples().saturating_mul(2);
        let too_many = || internal(format!("the arm {} has too many pairs", arm.tag()));
        let (pairs, failure) = match self.represented(index)? {
            None => {
                let exact = u64::try_from(self.joint_product(plan)).map_err(|_| too_many())?;
                let count = u64::try_from(self.nodes(&plan.support)).map_err(|_| too_many())?;
                let node = |at| self.node(&plan.support, at);
                let mut failure = self.visit_nodes(index, PairKind::Exact, count, node, visit)?;
                let refilled = if self.others_vary(&plan.support) {
                    exact
                } else {
                    0
                };
                if failure.is_none() && refilled > 0 {
                    let parts = |at| self.values_of(&self.others, &[(&plan.support, at)]);
                    let refill = |at| parts(at).map(|values| self.record(values));
                    failure = self.visit_nodes(index, PairKind::Refilled, count, refill, visit)?;
                }
                let pairs = ArmPairs::new(arm.tag(), exact, 0, 0, sampled);
                (pairs.with_refilled(refilled), failure)
            }
            Some((reps, abstracted)) => {
                let free = self.nodes(&reps.free);
                let nodes = (reps.nodes.len() as u128).saturating_mul(free);
                let represented = u64::try_from(nodes.saturating_mul(plan.events.size()))
                    .map_err(|_| too_many())?;
                let count = u64::try_from(nodes).map_err(|_| too_many())?;
                let node = |at| representative(self, &reps, free, at);
                let failure = self.visit_nodes(index, PairKind::Represented, count, node, visit)?;
                let pairs = ArmPairs::new(arm.tag(), 0, represented, abstracted, sampled);
                (pairs, failure)
            }
        };
        if failure.is_some() {
            return Ok((pairs, failure));
        }
        Ok((pairs, self.visit_samples(index, visit)?))
    }

    /// For each field of `Node`, in order, its name and two nodes that differ in that field
    /// alone, or not at all when the field has one value.
    ///
    /// # Errors
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub fn field_pairs(&self) -> Result<Vec<(&str, Value, Value)>, ObligationError> {
        (self.fields.iter().enumerate())
            .map(|(at, (name, domain))| {
                let last = u128::from(domain.size() > 1);
                Ok((name.as_str(), self.node(&[at], 0)?, self.node(&[at], last)?))
            })
            .collect()
    }

    /// Whether some field at a position outside `read` has two values.
    pub(super) fn others_vary(&self, read: &[usize]) -> bool {
        let mut fields = self.fields.iter().enumerate();
        fields.any(|(at, (_, domain))| domain.size() > 1 && !read.contains(&at))
    }

    /// The representatives of arm `index` and the pairs of its abstracted check, when the
    /// obligations check the arm abstracted alone; `None` when they check it jointly.
    ///
    /// # Errors
    /// The error of [`Obligations::check_arm`] when the arm fits neither check;
    /// [`ObligationError::Internal`] on an inconsistency of the check.
    pub(super) fn represented(
        &self,
        index: usize,
    ) -> Result<Option<(Representatives, u128)>, ObligationError> {
        let (arm, plan) = self.arm(index)?;
        let joint = self.joint_product(plan);
        let fits = joint <= u128::from(self.settings.budget());
        let refused = || match self.check_at(index) {
            Err(error) => error,
            Ok(_) => internal(format!("the arm {} fits no check yet passes", arm.tag())),
        };
        if joint <= u128::from(self.settings.abstraction_limit()) || arm.operators().is_empty() {
            return if fits { Ok(None) } else { Err(refused()) };
        }
        match self.abstracted(index)? {
            AbstractOutcome::Ran(_, _, product, None) => {
                Ok(Some((self.representatives(index)?, product)))
            }
            AbstractOutcome::Ran(_, _, _, Some(_))
            | AbstractOutcome::OverBudget(_)
            | AbstractOutcome::TooManyResults(_)
            | AbstractOutcome::OperatorFailed(..) => {
                if fits {
                    Ok(None)
                } else {
                    Err(refused())
                }
            }
        }
    }

    /// Passes `visit` the pairs of arm `index` of the kind `kind`: each of the `count` nodes
    /// `node` gives by index, times every event of the arm's tag.
    fn visit_nodes<W, F, I, V, N>(
        &self,
        index: usize,
        kind: PairKind,
        count: u64,
        node: N,
        (worker, visit): &(I, V),
    ) -> Result<Option<F>, ObligationError>
    where
        W: Send,
        F: Send,
        I: Fn() -> W + Sync,
        V: Fn(&mut W, &AdmittedPair<'_>) -> Option<F> + Sync,
        N: Fn(u128) -> Result<Value, ObligationError> + Sync,
    {
        let (arm, plan) = self.arm(index)?;
        let size = plan.events.size();
        let missing = |at: u128| internal(format!("the arm {} has no event {at}", arm.tag()));
        let event_at = |at: u128| plan.events.get(at).ok_or_else(|| missing(at));
        let shared: Vec<Value> = if size <= SHARED_EVENTS {
            (0..size).map(event_at).collect::<Result<_, _>>()?
        } else {
            Vec::new()
        };
        let found = search(
            count,
            self.settings.threads(),
            worker,
            |worker, at| -> Option<Stop<F>> {
                let node = match node(u128::from(at)) {
                    Ok(node) => node,
                    Err(error) => return Some(Err(error)),
                };
                let mut pair = |event: &Value| {
                    visit(worker, &AdmittedPair::new(arm.tag(), kind, &node, event))
                };
                if size <= SHARED_EVENTS {
                    return shared.iter().find_map(pair).map(Ok);
                }
                (0..size).find_map(|position| match event_at(position) {
                    Ok(event) => pair(&event).map(Ok),
                    Err(error) => Some(Err(error)),
                })
            },
        );
        found.failure.map(|(_, stop)| stop).transpose()
    }

    /// Passes `visit` the pairs of the check of arm `index`'s read set: for each sample, its
    /// whole node and the copy with the fields the arm does not read drawn again, each with the
    /// sample's event.
    fn visit_samples<W, F, I, V>(
        &self,
        index: usize,
        (worker, visit): &(I, V),
    ) -> Result<Option<F>, ObligationError>
    where
        W: Send,
        F: Send,
        I: Fn() -> W + Sync,
        V: Fn(&mut W, &AdmittedPair<'_>) -> Option<F> + Sync,
    {
        let (arm, plan) = self.arm(index)?;
        let (samples, seed) = (self.settings.samples(), self.settings.seed());
        let found = search(
            samples,
            self.settings.threads(),
            worker,
            |worker, at| -> Option<Stop<F>> {
                let (full, other, event) = match self.sample_values(plan, Sampler::new(seed, at)) {
                    Ok(drawn) => drawn,
                    Err(error) => return Some(Err(error)),
                };
                for node in [self.record(full), self.record(other)] {
                    let pair = AdmittedPair::new(arm.tag(), PairKind::Sampled, &node, &event);
                    if let Some(failure) = visit(worker, &pair) {
                        return Some(Ok(failure));
                    }
                }
                None
            },
        );
        found.failure.map(|(_, stop)| stop).transpose()
    }

    /// The fields of the whole node, of its copy and the event the check of `plan`'s read set
    /// draws from `sampler`.
    fn sample_values(
        &self,
        plan: &ArmPlan,
        mut sampler: Sampler,
    ) -> Result<(Vec<Value>, Vec<Value>, Value), ObligationError> {
        self.draw_sample(plan, &plan.support, &mut sampler)
    }
}

/// The representative node at `at` of `reps`, whose fields read besides the calls take `free`
/// values: the representative `at / free` with those fields at the digits of `at % free`.
fn representative(
    obligations: &Obligations<'_>,
    reps: &Representatives,
    free: u128,
    at: u128,
) -> Result<Value, ObligationError> {
    let free = free.max(1);
    let called = usize::try_from(at / free)
        .ok()
        .and_then(|i| reps.nodes.get(i))
        .map(|(node, _)| *node)
        .ok_or_else(|| internal(format!("no representative {at}")))?;
    obligations.node_of(&[(&reps.called, called), (&reps.free, at % free)])
}
