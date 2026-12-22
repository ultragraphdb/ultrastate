// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::prelude::PRELUDE;
use crate::types::spec_file::LICENCE;

/// The cases in one list.
const LIST: usize = 100;

/// One list of cases: what it holds, its name, its type and the function that checks a case.
struct List {
    what: String,
    name: String,
    check: String,
    items: Vec<String>,
}

/// A case file: lists of cases at one configuration, with a theorem that each case agrees.
pub(in crate::types::cases) struct CaseFile {
    name: String,
    heading: String,
    definitions: Vec<String>,
    /// Definitions that name nodes, written after the nodes.
    named: Vec<String>,
    lists: Vec<List>,
    pub(in crate::types::cases) cases: usize,
}

impl CaseFile {
    /// The file `name`, which heads its text with `heading` and defines the instance of
    /// `Constants` that `constants` gives.
    pub(in crate::types::cases) fn new(name: &str, heading: &str, constants: &str) -> Self {
        let instance = format!("#[local] Instance constants' : Constants := {constants}.\n");
        Self {
            name: name.to_owned(),
            heading: heading.to_owned(),
            definitions: vec![instance],
            named: Vec::new(),
            lists: Vec::new(),
            cases: 0,
        }
    }

    /// The file's name, `.v` included.
    pub(in crate::types::cases) fn name(&self) -> &str {
        &self.name
    }

    /// Adds `text`, a definition or more, after those before.
    pub(in crate::types::cases) fn define(&mut self, text: &str) {
        self.definitions.push(text.to_owned());
    }

    /// Adds `text`, definitions that name nodes, after the nodes.
    pub(in crate::types::cases) fn define_named(&mut self, text: &str) {
        self.named.push(text.to_owned());
    }

    /// Adds the cases `items`, each checked by `check`, which takes a value of `ty`, in lists of
    /// 100 named after `kind`, which hold `what`.
    pub(in crate::types::cases) fn add(
        &mut self,
        (what, kind): (&str, &str),
        (check, ty): (&str, &str),
        items: Vec<String>,
    ) {
        self.cases += items.len();
        let mut items = items.into_iter().peekable();
        while items.peek().is_some() {
            let list: Vec<String> = items.by_ref().take(LIST).collect();
            let number = self.lists.iter().filter(|known| known.what == what).count() + 1;
            self.lists.push(List {
                what: what.to_owned(),
                name: format!("{kind}{number}'"),
                check: check.to_owned(),
                items: list,
            });
            let Some(last) = self.lists.last_mut() else {
                continue;
            };
            last.name = format!("{} : list ({ty})", last.name);
        }
    }

    /// The text, with `nodes`, the definitions of the nodes the cases name, before the lists.
    pub(in crate::types::cases) fn text(&self, nodes: &str) -> String {
        let mut out = format!("{LICENCE}(* {} *)\n{PRELUDE}\n", self.heading);
        for definition in &self.definitions {
            out.push_str(definition);
        }
        out.push('\n');
        out.push_str(nodes);
        for definition in &self.named {
            out.push_str(definition);
        }
        let mut checked = Vec::new();
        for (place, list) in self.lists.iter().enumerate() {
            let (name, _) = list.name.split_once(" : ").unwrap_or((&list.name, ""));
            out.push_str(&format!("\n(* List {}: {} *)\n", place + 1, list.what));
            out.push_str(&format!("Definition {} := [\n  ", list.name));
            out.push_str(&list.items.join(";\n  "));
            out.push_str("].\n");
            checked.push(format!("map {} {name}", list.check));
        }
        out.push_str(&format!(
            "\nDefinition checked' : list (list bool) := [\n  {}].\n",
            checked.join(";\n  ")
        ));
        out.push_str(THEOREM);
        out
    }
}

/// The theorem of every case file, and the cases that disagree where it does not hold.
const THEOREM: &str = "
Definition all_cases : bool := every' (every' (fun b : bool => b)) checked'.

Theorem agree : all_cases = true.
Proof.
  first
    [ vm_compute; reflexivity
    | let w := eval vm_compute in (wrong' 1 checked') in
      fail 1 \"These cases disagree, each as (list, case):\" w ].
Qed.
";
