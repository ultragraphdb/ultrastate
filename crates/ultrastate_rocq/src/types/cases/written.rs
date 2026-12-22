// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Value;

use super::chosen::Chosen;
use super::steps::Steps;
use super::subject::State;
use super::text::{CaseFile, Writer};
use crate::RocqError;
use crate::types::ir::{Ty, UnionTy};

/// The most cases in one file; a state counts once, and once more for each successor.
const FILE: usize = 5_000;

/// The case files of one configuration.
pub(super) struct Written<'a> {
    pub(super) writer: Writer<'a>,
    /// The beginning of each file's name.
    pub(super) stem: String,
    /// The configuration, as `proof.txt` names it.
    pub(super) configuration: String,
    /// The instance of `Constants`.
    pub(super) constants: String,
    /// The name and the text of each file written.
    pub(super) files: Vec<(String, String)>,
}

impl Written<'_> {
    fn file(&self, kind: &str, number: Option<usize>) -> CaseFile {
        let (name, part) = match number {
            Some(number) => (
                format!("{}_{kind}_{number}.v", self.stem),
                format!(", part {number}"),
            ),
            None => (format!("{}_{kind}.v", self.stem), String::new()),
        };
        let heading = format!("The cases of {} at {}{part}.", kind, self.configuration);
        CaseFile::new(&name, &heading, &self.constants)
    }

    fn done(&mut self, file: &CaseFile) -> Result<(), RocqError> {
        let nodes = self.writer.nodes()?;
        self.files.push((file.name().to_owned(), file.text(&nodes)));
        Ok(())
    }

    /// The cases of `InitNode`, of the equality of nodes, of `Init` and of the assumptions.
    pub(super) fn start(
        &mut self,
        init_nodes: &[(Value, Value)],
        equal: &[(Value, Value, bool)],
        initial: &[State],
        is_assumed: bool,
    ) -> Result<(), RocqError> {
        let mut file = self.file("start", None);
        let node = self.writer.node().to_owned();
        let init_node = if self.writer.translation.cluster.is_some() {
            "InitNode (fst c)"
        } else {
            "InitNode"
        };
        file.define(&self.writer.same_state()?);
        file.define(&format!(
            "Definition init_node_ok' (c : Z * {node}) : bool := Node_eqb ({init_node}) (snd c).\n\
             Definition equal_ok' (c : {node} * {node} * bool) : bool :=\n  \
             let '(a, b, e) := c in if Bool.eqb (Node_eqb a b) e then Bool.eqb (Node_eqb b a) e else false.\n\
             Definition init_ok' (c : list StateX) : bool := same_set' same_state' [initX] c.\n\
             Definition assumed_ok' (c : bool) : bool := Bool.eqb AssumptionsX c.\n"
        ));
        let mut ids = Vec::new();
        for (id, value) in init_nodes {
            let id = self.writer.value(&Ty::Int, id)?;
            ids.push(format!("({id}, {})", self.writer.node_name(value)?));
        }
        let node_ty = Ty::Record(node.clone());
        let at = format!("Z * {node}");
        file.add(
            ("InitNode of each node", "init_nodes"),
            ("init_node_ok'", &at),
            ids,
        );
        let mut pairs = Vec::new();
        for (a, b, is_equal) in equal {
            let (a, b) = (
                self.writer.value(&node_ty, a)?,
                self.writer.value(&node_ty, b)?,
            );
            pairs.push(format!("({a}, {b}, {is_equal})"));
        }
        let pair = format!("{node} * {node} * bool");
        file.add(
            ("the equality of nodes", "equal_nodes"),
            ("equal_ok'", &pair),
            pairs,
        );
        let states: Result<Vec<String>, RocqError> = initial
            .iter()
            .map(|state| self.writer.state(state))
            .collect();
        let init = vec![format!("[{}]", states?.join(";\n    "))];
        file.add(
            ("the initial states", "initial"),
            ("init_ok'", "list StateX"),
            init,
        );
        let assumed = vec![is_assumed.to_string()];
        file.add(
            ("the truth of the assumptions", "assumed"),
            ("assumed_ok'", "bool"),
            assumed,
        );
        self.done(&file)
    }

    /// The cases of `Step` on `pairs`, which `steps` gives, nodes and events by their places.
    pub(super) fn steps(
        &mut self,
        pairs: &[(usize, usize)],
        steps: &Steps,
    ) -> Result<(), RocqError> {
        let node = self.writer.node().to_owned();
        let check = format!(
            "Definition step_ok' (c : {node} * Event * {node} * list Message) : bool :=\n  \
             let '(s, e, t, o) := c in let r := Step s e in\n  \
             if Node_eqb (node r) t then seq' Message_eqb (out r) o else false.\n"
        );
        let ty = format!("{node} * Event * {node} * list Message");
        for (number, chunk) in pairs.chunks(FILE).enumerate() {
            let mut file = self.file("steps", Some(number + 1));
            file.define(&check);
            let mut items = Vec::new();
            for pair in chunk {
                let outcome = steps.outcome(*pair)?;
                let (from, to) = (steps.nodes.value(pair.0)?, steps.nodes.value(outcome.node)?);
                let event = steps.events.value(pair.1)?;
                let sent: Result<Vec<String>, RocqError> = (outcome.sent.iter())
                    .map(|message| self.writer.value(&Ty::Union(UnionTy::Message), message))
                    .collect();
                items.push(format!(
                    "({}, {}, {}, [{}])",
                    self.writer.node_name(from)?,
                    self.writer.value(&Ty::Union(UnionTy::Event), event)?,
                    self.writer.node_name(to)?,
                    sent?.join("; ")
                ));
            }
            file.add(
                ("Step on a node and an event", "steps"),
                ("step_ok'", &ty),
                items,
            );
            self.done(&file)?;
        }
        Ok(())
    }

    /// The cases of `Next` and of the properties in the states `chosen`.
    pub(super) fn states(&mut self, chosen: &[Chosen]) -> Result<(), RocqError> {
        let properties: Vec<String> = (self.writer.translation.properties.iter())
            .map(|name| format!("{name}X x"))
            .collect();
        let checks = format!(
            "Definition next_ok' (c : StateX * (StateX -> list StateX)) : bool :=\n  \
             let (x, f) := c in same_set' same_state' (nextX x) (f x).\n\
             Definition truths_ok' (c : StateX * list bool) : bool :=\n  \
             let (x, t) := c in seq' Bool.eqb [{}] t.\n",
            properties.join("; ")
        );
        let (mut start, mut number) = (0, 0);
        while start < chosen.len() {
            let mut end = start;
            let mut weight = 0;
            while let Some(one) = chosen.get(end) {
                if weight > 0 && weight + 1 + one.successors.len() > FILE {
                    break;
                }
                weight += 1 + one.successors.len();
                end += 1;
            }
            number += 1;
            let mut file = self.file("states", Some(number));
            file.define(&self.writer.same_state()?);
            file.define(&checks);
            self.state_cases(&mut file, chosen, start, end)?;
            self.done(&file)?;
            start = end;
        }
        Ok(())
    }

    fn state_cases(
        &mut self,
        file: &mut CaseFile,
        chosen: &[Chosen],
        start: usize,
        end: usize,
    ) -> Result<(), RocqError> {
        let (mut states, mut next, mut truths) = (String::new(), Vec::new(), Vec::new());
        for (place, one) in chosen.iter().enumerate().take(end).skip(start) {
            let name = format!("x{place}'");
            states.push_str(&format!(
                "Definition {name} : StateX := {}.\n",
                self.writer.state(&one.state)?
            ));
            let successors: Result<Vec<String>, RocqError> = (one.successors.iter())
                .map(|successor| self.writer.successor(&one.state, successor))
                .collect();
            next.push(format!(
                "({name}, fun s' : StateX => [\n    {}])",
                successors?.join(";\n    ")
            ));
            let shown: Vec<String> = one
                .truths
                .properties
                .iter()
                .map(ToString::to_string)
                .collect();
            truths.push(format!("({name}, [{}])", shown.join("; ")));
        }
        file.define_named(&states);
        let next_ty = "StateX * (StateX -> list StateX)";
        file.add(
            ("the successors of a state under Next", "next"),
            ("next_ok'", next_ty),
            next,
        );
        let truth_ty = "StateX * list bool";
        file.add(
            ("the truth of the properties in a state", "truths"),
            ("truths_ok'", truth_ty),
            truths,
        );
        Ok(())
    }
}
