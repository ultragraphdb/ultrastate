// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:24:28 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 6bb7563aa8adec533324d87c0defbfc366823f6816d44117957f4af2f1cdb72f

//! The claims of a receipt, each with how it is established, and what it does not claim.

use std::fmt;

use ultrastate_tla::ModelCheck;

use super::conformance_receipt_display::{names, plain};
use super::ConformanceReceipt;
use crate::utils::sources::thousands;
use crate::ControlRun;

/// The characters of a control's failure a receipt quotes.
const QUOTED: usize = 100;

impl ConformanceReceipt {
    /// The section "Claims".
    pub(super) fn claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## Claims\n")?;
        writeln!(f, "Each claim holds within the bounds above.\n")?;
        self.spec_claims(f)?;
        self.cluster_claims(f)?;
        self.carried_claims(f)?;
        self.step_claims(f)?;
        if let Some(control) = &self.control {
            control_claim(f, control)?;
        }
        writeln!(f)
    }

    /// The claims `tla-rs` model-checks on the cluster specification.
    fn spec_claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = &self.model_check;
        let searched = format!(
            "{} distinct states ({} generated, depth {} counting the initial state as 1)",
            thousands(c.distinct().unwrap_or(0)),
            thousands(c.generated().unwrap_or(0)),
            c.depth().unwrap_or(0)
        );
        if !c.invariants().is_empty() {
            let verb = if c.invariants().len() == 1 {
                "holds"
            } else {
                "hold"
            };
            let deadlock = if c.checks_deadlock() {
                ", and none deadlocks"
            } else {
                ""
            };
            writeln!(
                f,
                "- **Invariants of the specification.** {} {verb} in every reachable state of \
                 the cluster specification{deadlock}. *Model-checked by `tla-rs`* on its \
                 {searched}.",
                names(c.invariants())
            )?;
        }
        for property in c.properties() {
            let refines = c
                .refined_module(property)
                .map_or_else(String::new, |module| {
                    format!(", which states that it refines `{module}`")
                });
            writeln!(
                f,
                "- **`{property}` of the specification.** Every behaviour of the cluster \
                 specification satisfies `{property}`{refines}. *Model-checked by `tla-rs`* on \
                 the same states: {}.",
                parts(c, property).join("; ")
            )?;
        }
        Ok(())
    }

    /// The claims that tie the generated cluster to the specification through α.
    fn cluster_claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let edges = self.edges.edges().unwrap_or_default();
        let explored = self.steps.receipt();
        let states = thousands(explored.map_or(0, ultrastate_sweep::Receipt::states));
        writeln!(
            f,
            "- **Initial states.** α maps the generated cluster's initial states onto the \
             specification's: equal as sets under `tla-rs`'s equality. *Checked through the \
             oracle* on {} initial {}.",
            self.initial_states,
            if self.initial_states == 1 {
                "state"
            } else {
                "states"
            }
        )?;
        writeln!(
            f,
            "- **Successors.** The successors of every reachable state of the generated cluster, \
             through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's \
             inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on \
             each state it expands: {} successors generated ({} distinct), {} from `tla-rs` ({} \
             distinct), on all {states} states, as many as `ultrastate_sweep` explores of the \
             generated cluster ({} steps, depth {}). For the successors, `tla-rs` computes \
             `Step` once on each of its {} distinct pairs of node and event.",
            thousands(edges.generated()),
            thousands(edges.generated_distinct()),
            thousands(edges.spec()),
            thousands(edges.spec_distinct()),
            thousands(explored.map_or(0, ultrastate_sweep::Receipt::steps)),
            explored.map_or(0, ultrastate_sweep::Receipt::depth),
            thousands(self.model_check.steps_computed().unwrap_or(0))
        )?;
        let alpha = self.alpha.alpha();
        let types: Vec<String> = (alpha.map(|a| a.counts()).unwrap_or_default().iter())
            .map(|c| format!("`{}` ({})", c.name(), thousands(c.values())))
            .collect();
        writeln!(
            f,
            "- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is \
             `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, \
             each given back by α's inverse: {}; and on the {} nodes. *Checked on the reachable \
             states*: α's inverse gives each of the {states} reachable states back from its α \
             (*Successors*), so no two share an α; and by *Initial states* and *Successors* α \
             maps them onto the {} distinct states of `tla-rs`, as many.",
            types.join(", "),
            alpha.map_or(0, |a| a.init_nodes_compared()),
            thousands(self.model_check.distinct().unwrap_or(0))
        )?;
        writeln!(
            f,
            "- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable \
             states onto the specification's that maps the initial states to the initial states \
             and the successors of each state to those of its image: a bisimulation of the two \
             reachable state graphs. *Follows from* *Initial states*, *Successors* and *α \
             one-to-one*."
        )
    }

    /// The claims of the specification that hold for the generated cluster too.
    fn carried_claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = &self.model_check;
        let safe: Vec<&String> = (c.properties().iter())
            .filter(|p| !c.temporal_properties().contains(p))
            .collect();
        let mut held = Vec::new();
        if !c.invariants().is_empty() {
            let verb = if c.invariants().len() == 1 {
                "holds"
            } else {
                "hold"
            };
            held.push(format!(
                "{} {verb} in every reachable state of the generated cluster",
                names(c.invariants())
            ));
        }
        if !safe.is_empty() {
            let refined: Vec<String> = (safe.iter())
                .filter_map(|p| {
                    c.refined_module(p)
                        .map(|m| format!("`{p}` (it refines `{m}`)"))
                })
                .chain(
                    (safe.iter())
                        .filter(|p| c.refined_module(p).is_none())
                        .map(|p| format!("`{p}`")),
                )
                .collect();
            held.push(format!(
                "each of its behaviours satisfies {}",
                plain(&refined)
            ));
        }
        if held.is_empty() {
            return Ok(());
        }
        let translated = if self.properties.is_empty() {
            String::new()
        } else {
            format!(
                " The exploration also checks {} on the generated cluster itself, as the core \
                 translates it: none violated.",
                names(&self.properties)
            )
        };
        writeln!(
            f,
            "- **Claims of the generated cluster.** Through α, {}. *Follows from* the claims of \
             the specification and *Bisimulation*.{translated}",
            held.join(", and ")
        )
    }

    /// The claims of step agreement and of the obligations.
    fn step_claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (applied, checked) = self.steps.pairs().unwrap_or_default();
        writeln!(
            f,
            "- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, \
             through α on the next state and the outbox, on every distinct pair of node and \
             event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by \
             `tla-rs`*: {} pairs applied, {} checked.",
            thousands(applied),
            thousands(checked)
        )?;
        if let Some(steps) = self.obligation_steps.obligations() {
            let arms = steps.arms();
            writeln!(
                f,
                "- **Step agreement on the obligations' pairs.** The generated `step` and `Step` \
                 agree on every pair of node and event the obligations admit, each decoded by \
                 α's inverse and given back by α. *Checked through `tla-rs`*: {} pairs, {} of \
                 the arms' joint checks, {} of these again with the unread fields at other \
                 values, {} representing abstracted calls, {} of the read-set checks.",
                thousands(steps.checked()),
                thousands(arms.iter().map(|a| a.exact()).sum::<u64>()),
                thousands(arms.iter().map(|a| a.refilled()).sum::<u64>()),
                thousands(arms.iter().map(|a| a.represented()).sum::<u64>()),
                thousands(arms.iter().map(|a| a.sampled()).sum::<u64>())
            )?;
            let classes: u64 = steps.classes().iter().sum();
            let swept = if classes == 0 {
                String::new()
            } else {
                format!(
                    " An arm whose calls the obligations abstract is compared on every value of \
                     the fields it reads: {} pairs.",
                    thousands(classes)
                )
            };
            writeln!(
                f,
                "- **Step agreement on every pair.** The generated `step` and `Step` agree on \
                 every node of `Node`, reachable or not, and every event of `Event`. *Follows \
                 from* *Step agreement on the obligations' pairs*, which hold every value of the \
                 fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields \
                 each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that \
                 each of the {} arms of `step` reads no other.{swept} `docs/PROOF_TRANSFER.md` of \
                 ultrastate gives the argument.",
                steps.reads().arms().len()
            )?;
        }
        self.obligation_claims(f)
    }

    /// The claims of the obligations of each arm.
    fn obligation_claims(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and \
             sends at most the outbox's capacity of messages, each in `Message`, on every \
             type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s \
             obligations* with their default settings and a budget of {} evaluations a check, \
             arm by arm:",
            thousands(self.budget)
        )?;
        for arm in self
            .obligations
            .as_ref()
            .map(|r| r.arms())
            .unwrap_or_default()
        {
            let how = if arm.is_abstracted() {
                let ops: Vec<&str> = arm.operators().iter().map(|o| o.operator()).collect();
                format!(
                    "its calls of {} abstracted by their result sets",
                    names(&ops)
                )
            } else {
                format!("{} pairs jointly", thousands(arm.joint()))
            };
            let samples = thousands(arm.samples());
            writeln!(
                f,
                "  - `{}`: {how}; its read set confirmed on {samples} random nodes",
                arm.tag()
            )?;
        }
        Ok(())
    }
}

/// How `tla-rs` checks the parts of the property `name` of `c`.
fn parts(c: &ModelCheck, name: &String) -> Vec<&'static str> {
    [
        (
            c.initial_predicates(),
            "its state predicates hold of every initial state",
        ),
        (c.state_properties(), "its `[]P` holds of every state"),
        (
            c.action_properties(),
            "its action `[A]_v` holds of every step",
        ),
        (
            c.temporal_properties(),
            "its temporal parts hold, by liveness checking",
        ),
    ]
    .into_iter()
    .filter(|(names, _)| names.contains(name))
    .map(|(_, part)| part)
    .collect()
}

/// The claim of the bug control `control`, which is caught.
fn control_claim(f: &mut fmt::Formatter<'_>, control: &ControlRun) -> fmt::Result {
    let quoted = |mode| {
        let failure = control.failure(mode).unwrap_or_default();
        let cut: String = failure.chars().take(QUOTED).collect();
        if cut.len() < failure.len() {
            format!("{cut}…")
        } else {
            cut
        }
    };
    writeln!(
        f,
        "- **The checks catch a deliberate bug.** The control `{}`, generated from the model {}, \
         fails both checks held to this model: step agreement (\"{}\") and the successor sets \
         (\"{}\"); held to its own model, both pass, step agreement {} and the successor sets \
         {}. *Run* on one thread, each check bounded at {} states.",
        control.name(),
        control.own_model().unwrap_or("it names"),
        quoted("steps"),
        quoted("edges"),
        control.own_ended("steps").unwrap_or_default(),
        control.own_ended("edges").unwrap_or_default(),
        thousands(ControlRun::BOUND)
    )
}
