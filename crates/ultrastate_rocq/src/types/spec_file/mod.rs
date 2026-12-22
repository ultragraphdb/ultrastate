// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `Spec.v`: the specification in Rocq.

pub(crate) mod domains;
pub(crate) mod machine;
mod single;
mod types_of;

pub(crate) use types_of::fields;

use crate::RocqError;
use crate::types::doc::Doc;
use crate::types::ir::{Arith, Term, Ty};
use crate::types::printer::{Mentions, Piece, Printer, level};
use crate::types::schema::{Body, Definition};
use crate::types::translation::Translation;

/// The licence comment every generated file begins with.
pub(crate) const LICENCE: &str = "\
(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the \"License\").
 * SPDX-License-Identifier: Apache-2.0
 *)
";

/// What the text imports.
const IMPORTS: &str = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
";

/// What the text imports where it uses sequences; `Exec.v` and the proofs import it with `Spec`.
const SEQUENCES: &str = "From UltraState Require Export Sequences.\n";

/// The text of `Spec.v` for `translation`.
pub(crate) fn text(translation: &Translation) -> Result<String, RocqError> {
    let printer = Printer::new(&translation.schema, &translation.types());
    let definitions = &translation.schema.definitions;
    let mut out = vec![LICENCE.to_owned() + IMPORTS];
    out.push(types_of::text(translation, &printer));
    out.push("Section Machine.\nContext {C : Constants}.\n".to_owned());
    let plain: Vec<&Definition> = definitions
        .iter()
        .filter(|definition| !definition.of_state)
        .collect();
    out.push(listed(&printer, &plain));
    out.push(domains::text(translation, &printer));
    out.push(match &translation.cluster {
        Some(cluster) => machine::text(translation, cluster, &printer),
        None => single::text(translation, &printer),
    });
    let of_state: Vec<&Definition> = definitions
        .iter()
        .filter(|definition| definition.of_state)
        .collect();
    out.push(listed(&printer, &of_state));
    let assumed = printer.proposition(&Term::and(translation.assumptions.clone()));
    out.push(defined("Assumptions : Prop", assumed.at(level::OPEN)));
    out.push("End Machine.\n".to_owned());
    let folded = kept_folded(&plain);
    if !folded.is_empty() {
        out.push(folded);
    }
    if printer.uses_sequences() {
        out[0].push_str(SEQUENCES);
    }
    printer.finish()?;
    Ok(out.join("\n"))
}

/// `Definition head := body.`
pub(crate) fn defined(head: &str, body: Doc) -> String {
    let row = vec![
        Doc::text(&format!("Definition {head} :=")),
        Doc::indent(vec![Doc::Break, body]),
        Doc::text("."),
    ];
    Doc::group(row).render(0, 0) + "\n"
}

/// `template` with each of the words of `words` replaced in one pass, so that no replacement is
/// read again.
pub(crate) fn fill(template: &str, words: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while !rest.is_empty() {
        let found = words.iter().find(|(word, _)| rest.starts_with(word));
        if let Some((word, value)) = found {
            out.push_str(value);
            rest = &rest[word.len()..];
        } else {
            let first = rest.chars().next().map_or(1, char::len_utf8);
            out.push_str(&rest[..first]);
            rest = &rest[first..];
        }
    }
    out
}

/// Each of `definitions`, with a comment where a module begins.
pub(crate) fn listed(printer: &Printer<'_>, definitions: &[&Definition]) -> String {
    let mut out = String::new();
    let mut module = "";
    for definition in definitions {
        if definition.module != module {
            module = &definition.module;
            out.push_str(&format!("(* {module} *)\n"));
        }
        printer.at(&definition.place);
        out.push_str(&definition_text(printer, definition));
    }
    printer.at_none();
    out
}

/// The text of one definition.
pub(crate) fn definition_text(printer: &Printer<'_>, definition: &Definition) -> String {
    let mut head = definition.name.clone();
    if definition.of_state {
        head.push_str(" (st : State)");
    }
    for (name, ty) in &definition.parameters {
        head.push_str(&format!(" ({name} : {})", printer.ty(ty, false)));
    }
    let body = match &definition.body {
        Body::Set(x, set) => {
            head.push_str(&format!(" ({x} : Z) : Prop"));
            printer.member(&Term::name(x), set)
        }
        Body::Term(term) if definition.of_state && definition.result == Ty::Bool => {
            head.push_str(" : Prop");
            printer.proposition(term)
        }
        Body::Term(term) => {
            head.push_str(&format!(" : {}", printer.ty(&definition.result, false)));
            printer.program(term)
        }
    };
    defined(&head, body.at(level::OPEN))
}

/// The commands that keep those of `definitions` folded that search a range or divide.
pub(crate) fn kept_folded(definitions: &[&Definition]) -> String {
    let opaque = definitions.iter().filter(|item| is_opaque(item));
    let lines = opaque.map(|item| format!("Arguments {} : simpl never.\n", item.name));
    lines.collect()
}

/// Whether the proofs keep `definition` folded: it searches a range or divides.
pub(crate) fn is_opaque(definition: &Definition) -> bool {
    let Body::Term(term) = &definition.body else {
        return false;
    };
    term.any(&|inner| {
        matches!(
            inner,
            Term::Choose(..)
                | Term::Card(..)
                | Term::All(..)
                | Term::Exists(..)
                | Term::Arith(Arith::Div | Arith::Mod, _, _)
        )
    })
}

/// The parameters `binders` where `body` uses them, `_` elsewhere.
pub(crate) fn used(binders: &[String], body: &impl Mentions) -> Vec<String> {
    let name = |x: &String| {
        if body.mentions(x) {
            x.clone()
        } else {
            "_".to_owned()
        }
    };
    binders.iter().map(name).collect()
}

/// `parts` as one conjunction.
pub(crate) fn conjunction(parts: Vec<Piece>) -> Doc {
    if parts.is_empty() {
        return Doc::text("True");
    }
    let parts = parts
        .into_iter()
        .map(|part| part.at(level::AND - 1))
        .collect();
    Doc::group(vec![Doc::joined(parts, " /\\")])
}
