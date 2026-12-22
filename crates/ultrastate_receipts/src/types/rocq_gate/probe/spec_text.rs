// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the gate reads from the text of a generated `Spec.v`, to state lemmas and equivalences.
//! A misreading makes a statement that Rocq refuses.

/// The text of a generated `Spec.v`, its white space as single spaces.
#[derive(Clone, Debug)]
pub(super) struct SpecText(String);

impl SpecText {
    pub(super) fn new(text: &str) -> Self {
        Self(text.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    /// What follows `start` in the text, up to `end`.
    fn between(&self, start: &str, end: &str) -> Option<&str> {
        let (_, rest) = self.0.split_once(start)?;
        rest.split_once(end).map(|(found, _)| found)
    }

    /// The definition of `Next`.
    fn next(&self) -> Option<&str> {
        self.between("Definition Next (st st' : State) : Prop := ", ". ")
    }

    /// That `p` is a node, as `Next` says it.
    pub(super) fn is_node(&self) -> Option<&str> {
        let (_, rest) = self.next()?.split_once("exists p, ")?;
        rest.split_once(" /\\ ").map(|(found, _)| found)
    }

    /// The state variable that holds the network.
    pub(super) fn network(&self) -> Option<&str> {
        let (_, rest) = self.next()?.split_once("exists m, ")?;
        rest.split_once(" st m ").map(|(found, _)| found)
    }

    /// How many arguments the constructor `name` of the inductive type `of` takes; `None` where
    /// it has no such constructor.
    pub(super) fn arguments(&self, of: &str, name: &str) -> Option<usize> {
        let text = self.between(&format!("Inductive {of} := | "), ". ")?;
        let mut constructors = text.split(" | ").map(|each| (word(each), each));
        let (_, found) = constructors.find(|(known, _)| *known == name)?;
        let mut count = 0;
        for binder in groups(found) {
            count += binder.split(" : ").next()?.split(' ').count();
        }
        Some(count)
    }

    /// Each variable of the state with its type.
    pub(super) fn variables(&self) -> Vec<(&str, &str)> {
        let fields = self.between("Record State := mkState { ", " }.");
        fields
            .into_iter()
            .flat_map(|fields| fields.split("; "))
            .filter_map(|field| field.split_once(" : "))
            .collect()
    }
}

/// The first word of `text`.
fn word(text: &str) -> &str {
    text.split(' ').next().unwrap_or_default()
}

/// The texts between the outermost parentheses of `text`.
fn groups(text: &str) -> Vec<&str> {
    let (mut found, mut depth, mut start) = (Vec::new(), 0_usize, 0);
    for (at, c) in text.char_indices() {
        if c == '(' {
            if depth == 0 {
                start = at + 1;
            }
            depth += 1;
        } else if c == ')' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                found.push(&text[start..at]);
            }
        }
    }
    found
}

/// How many arguments the function type `ty` takes: its arrows outside parentheses.
pub(super) fn arrows(ty: &str) -> usize {
    let (mut depth, mut count) = (0_usize, 0);
    for word in ty.split(' ') {
        depth += word.matches('(').count();
        count += usize::from(word == "->" && depth == 0);
        depth = depth.saturating_sub(word.matches(')').count());
    }
    count
}
