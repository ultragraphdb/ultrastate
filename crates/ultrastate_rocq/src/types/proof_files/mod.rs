// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The files of a proof beside `Spec.v` and `Exec.v`.

mod crush;
mod kind;
mod lemma;
mod safety;
mod statement;

use crate::RocqError;
use crate::types::generated_file::GeneratedFile;
use crate::types::invariant::Conjunct;
use crate::types::printer::Printer;
use crate::types::spec_file::LICENCE;
use crate::types::translation::Translation;
use kind::Kind;

/// What the texts of the proof speak of.
struct Proof<'t> {
    translation: &'t Translation,
    printer: &'t Printer<'t>,
    kinds: Vec<Kind>,
    /// `Priest p`, that `p` is a node.
    is_node: String,
}

impl Proof<'_> {
    fn conjuncts(&self) -> &[Conjunct] {
        &self.translation.invariant.conjuncts
    }

    /// The names of the conjuncts.
    fn names(&self) -> Vec<&str> {
        let conjuncts = self.conjuncts().iter();
        conjuncts.map(|conjunct| conjunct.name.as_str()).collect()
    }
}

/// The files that prove the properties of `translation`, without the attempts at the lemmas
/// that `hand/` proves.
pub(crate) fn files(translation: &Translation) -> Result<Vec<GeneratedFile>, RocqError> {
    let printer = Printer::new(&translation.invariant.schema, &translation.types());
    let node = crate::types::ir::Term::name("p");
    let proof = Proof {
        translation,
        printer: &printer,
        kinds: kind::all(translation, &printer),
        is_node: printer
            .member(&node, &translation.node_ids)
            .doc
            .render(0, 0),
    };
    let mut files = vec![GeneratedFile::new("Terms.v", statement::terms(&proof))];
    for conjunct in proof.conjuncts() {
        let path = format!("inv/{}.v", conjunct.name);
        files.push(GeneratedFile::new(
            &path,
            statement::conjunct(&proof, conjunct),
        ));
    }
    files.push(GeneratedFile::new("Crush.v", crush::text(&proof)));
    files.push(GeneratedFile::new("Inv.v", statement::invariant(&proof)));
    let names = lemma::names(&proof);
    let by_hand = translation.by_hand();
    if let Some(unknown) = by_hand.iter().find(|name| !names.contains(name)) {
        let what = format!("hand/{unknown}.v, the name of no lemma");
        return Err(RocqError::new(&what, None));
    }
    let attempts = lemma::attempts(&proof).into_iter();
    files.extend(attempts.filter(|file| {
        let stem = file.path().file_stem().and_then(|stem| stem.to_str());
        !by_hand.iter().any(|name| Some(name.as_str()) == stem)
    }));
    files.push(GeneratedFile::new("Safety.v", safety::text(&proof, &names)));
    printer.finish()?;
    Ok(files)
}

/// The licence and what a file imports: the library, and the files `own` of the proof.
fn head(own: &[&str]) -> String {
    let own = filled("From Proof Require Import", own, " ", ".");
    format!(
        "{LICENCE}\
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
{own}
Import ListNotations.
Open Scope Z_scope.

"
    )
}

/// `head`, `items` with `between` after each but the last, and `end`, on lines of 100 columns.
fn filled(head: &str, items: &[&str], between: &str, end: &str) -> String {
    let mut out = head.to_owned();
    let mut column = head.len();
    for (at, item) in items.iter().enumerate() {
        let after = if at + 1 < items.len() {
            between.trim_end()
        } else {
            end
        };
        if column + 1 + item.len() + after.len() > 100 {
            out.push_str("\n  ");
            column = 2;
        } else {
            out.push(' ');
            column += 1;
        }
        out.push_str(item);
        out.push_str(after);
        column += item.len() + after.len();
    }
    out
}
