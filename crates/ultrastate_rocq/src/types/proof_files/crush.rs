// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Proof, filled, head};
use crate::types::ir::{Term, Ty, UnionTy};
use crate::types::schema::{Body, Definition};
use crate::types::spec_file::is_opaque;
use crate::types::translation::Variable;

/// `Crush.v`: the library's tactics with the names of this specification.
pub(super) fn text(proof: &Proof<'_>) -> String {
    let has_facts = proof.translation.has_facts();
    let mut imports = vec!["Spec", "Terms"];
    if has_facts {
        imports.push("Facts");
    }
    let mut out = head(&imports);
    if !has_facts {
        out.push_str(NO_FACTS);
    }
    out.push_str(&equalities(proof));
    out.push_str(&normal(proof));
    out.push_str(&saturation(proof));
    out.push_str(&next_state(proof));
    let programs = programs(proof);
    let programs: Vec<&str> = programs.iter().map(String::as_str).collect();
    let fixed: String = fixed(proof);
    let taken = filled("     unfold", &programs, ",", " in *;");
    out.push_str(&format!(
        "Ltac cases :=\n{fixed}  repeat progress (goal_apart; norm; frame; next_state;\n{taken}\n     \
         simpl in *; split_ifs; norm).\n"
    ));
    let domains = domains(proof);
    let domains: Vec<&str> = domains.iter().map(String::as_str).collect();
    let domains = filled("  unfold", &domains, ",", " in *;");
    let step = if proof.translation.cluster.is_some() {
        "Moves"
    } else {
        "Take"
    };
    let finish = FINISH.replace("DOMAINS", domains.trim_start());
    out.push_str(&finish.replace("STEP", step));
    out
}

/// The hooks for the protocol's own facts, which `Facts.v` defines where it exists.
const NO_FACTS: &str = "\
(* No Facts.v: nothing to add before a step is unfolded, nor while the hypotheses are
   instantiated, nor to close a goal. *)
Ltac facts_first := idtac.
Ltac facts_known := fail.
Ltac facts_close := fail.

";

const FINISH: &str = "\
Ltac discharge :=
  repeat match goal with
  | H : ?A -> ?B |- _ =>
      let HA := fresh in assert (HA : A) by (first [ assumption | unfold Member in *; close ]);
      specialize (H HA)
  end.
Ltac finish :=
  DOMAINS
  repeat progress (goal_apart; norm_whole; simpl in *; split_ifs);
  try solve [ assumption | contradiction | congruence | lia ];
  saturate_again; norm_whole; simpl in *; norm_whole; discharge; norm_whole;
  first [ facts_close
        | witness crush
        | match goal with |- _ \\/ _ => first [ left; solve [ assumption | close ] | right; finish ] end
        | unfold Member in *; simpl in *; close ]
with crush :=
  cases; try solve [ contradiction | congruence | discriminate ];
  saturate; norm; next_state; saturate; norm;
  try solve [ assumption | contradiction | congruence ]; finish.
(* What the protocol's facts say of the step, before it is unfolded. *)
Ltac begin_step := facts_first; unfold Assumptions, STEP in *.
";

/// The lemmas that `=` on enumerations and on records of values decides equality.
fn equalities(proof: &Proof<'_>) -> String {
    let mut out = String::new();
    for (name, is_enumeration) in decided(proof) {
        let by = if is_enumeration {
            "decide_constructors.".to_owned()
        } else {
            let known = decided(proof).into_iter().map(|(other, _)| other);
            let known = known.take_while(|known| *known != name);
            let known: String = known
                .map(|other| format!("apply {other}_eqb_is | "))
                .collect();
            format!("unfold {name}_eqb. decide_fields ltac:(first [ {known}apply d_list ]).")
        };
        out.push_str(&format!(
            "Lemma {name}_eqb_is : forall a b, decides (a = b) ({name}_eqb a b).\nProof. {by} Qed.\n\
             Lemma {name}_eqb_not : forall a b, {name}_eqb a b = false -> a <> b.\n\
             Proof. intros a b H E. apply {name}_eqb_is in E. congruence. Qed.\n"
        ));
    }
    out
}

/// The enumerations and the records that have a function `<name>_eqb`.
fn decided(proof: &Proof<'_>) -> Vec<(String, bool)> {
    let schema = &proof.translation.invariant.schema;
    let enumerations = schema.enumerations.iter();
    let mut names: Vec<(String, bool)> = enumerations
        .map(|enumeration| (enumeration.name.clone(), true))
        .collect();
    let records = schema.records.iter();
    names.extend(
        records
            .filter(|record| !schema.has_function(&Ty::Record(record.name.clone())))
            .map(|record| (record.name.clone(), false)),
    );
    names
}

/// `norm`: takes hypotheses and variables apart.
fn normal(proof: &Proof<'_>) -> String {
    let schema = &proof.translation.invariant.schema;
    let mut out = "\
Ltac norm_spec :=
  match goal with
  | H : Bool.eqb _ _ = true |- _ => apply eqb_prop in H
  | H : Bool.eqb _ _ = false |- _ => apply eqb_false_iff in H
"
    .to_owned();
    for (name, _) in decided(proof) {
        out.push_str(&format!(
            "  | H : {name}_eqb _ _ = true |- _ => apply {name}_eqb_is in H\n  \
             | H : {name}_eqb _ _ = false |- _ => apply {name}_eqb_not in H\n"
        ));
    }
    let records = schema.records.iter();
    let makes = records.map(|record| (record.make.clone(), record.fields.len()));
    let messages = schema.of(UnionTy::Message);
    let messages = messages.map(|message| (message.name.clone(), message.fields.len()));
    for (name, count) in makes.chain(messages).filter(|(_, count)| *count > 0) {
        let made = format!("{name}{}", " _".repeat(count));
        out.push_str(&format!("  | H : {made} = {made} |- _ => injection H as\n"));
    }
    out.push_str("  | m : Message |- _ => destruct m\n");
    for enumeration in &schema.enumerations {
        out.push_str(&format!(
            "  | x : {} |- _ => destruct x\n",
            enumeration.name
        ));
    }
    out.push_str(
        "  end.\nLtac norm := repeat first [ norm_core | norm_spec ]; subst.\n\
         (* The same without cases: a domain with a sentinel is a disjunction, and each would\n   \
         double the goals; lia reads them as they are. *)\n\
         Ltac norm_whole := repeat first [ norm_flat | norm_spec ]; subst.\n",
    );
    out
}

/// The state variables that hold sets, each with the number of its indices.
fn sets<'t>(proof: &'t Proof<'_>) -> impl Iterator<Item = (&'t str, usize)> {
    let variables = proof.translation.variables.iter();
    variables
        .filter(|variable| holds_set(variable))
        .map(|variable| (variable.name.as_str(), variable.indices.len()))
}

fn holds_set(variable: &Variable) -> bool {
    matches!(variable.held, Ty::SetOf(_))
}

/// `saturate`: instantiates what holds of every member, message and history entry.
fn saturation(proof: &Proof<'_>) -> String {
    let mut unary = "Ltac is_set R := match R with".to_owned();
    let mut facts = "Ltac is_fact T := match T with".to_owned();
    for (at, (name, count)) in sets(proof).enumerate() {
        let of_state = format!("{name} _{}", " _".repeat(count));
        let sign = if at == 0 { "" } else { " |" };
        unary.push_str(&format!("{sign} {of_state} => idtac"));
        facts.push_str(&format!("{sign} {of_state} _ => idtac"));
    }
    if sets(proof).next().is_none() {
        unary = "Ltac is_set R := fail".to_owned();
        facts = "Ltac is_fact T := fail".to_owned();
    } else {
        unary.push_str(" end");
        facts.push_str(" end");
    }
    format!(
        "{unary}.\n{facts}.\n\
         Ltac is_unary R := first [ is_set R | match R with Member _ => idtac end ].\n\
         Ltac sat_facts := first [ sat_core | sat_subset | facts_known | sat_arity is_fact | sat_mp ].\n\
         Ltac saturate := repeat first [ sat_unary is_unary | sat_facts ].\n\
         (* Once the domains are unfolded: see sat_member. *)\n\
         Ltac saturate_again := repeat first [ sat_unary is_set | sat_member | sat_facts ].\n"
    )
}

/// `next_state`: speaks of the state before the step, or of the initial values.
fn next_state(proof: &Proof<'_>) -> String {
    let mut out = "Ltac next_state :=\n  repeat match goal with\n".to_owned();
    for variable in &proof.translation.variables {
        let name = &variable.name;
        let count = variable.indices.len();
        let binders: Vec<String> = (1..=count).map(|n| format!("q{n}")).collect();
        let holes: String = (1..=count).map(|n| format!(" ?x{n}")).collect();
        let at: String = (1..=count).map(|n| format!(" x{n}")).collect();
        let blanks = " _".repeat(count);
        if holds_set(variable) {
            let bound = format!("{} y", binders.join(" "));
            let bound = bound.trim_start();
            let of = |state: &str| format!("{name} {state} {bound}");
            out.push_str(&format!(
                "  | H : forall {bound}, {now} <-> _, G : {name} ?s{blanks} _ |- _ => apply H in G\n  \
                 | H : forall {bound}, {now} <-> _ |- {name} ?s{blanks} _ => apply H\n  \
                 | H : forall {bound}, {now} <-> _ |- context [{name} ?s{blanks} _] =>\n      \
                 first [ rewrite !H | setoid_rewrite H ]\n",
                now = of("?s")
            ));
            let none = if count == 0 { "" } else { "_ -> " };
            let refute = if count == 0 {
                "destruct (H y G)".to_owned()
            } else {
                format!("exfalso; refine (H{at} y _ G); close")
            };
            out.push_str(&format!(
                "  | H : forall {bound}, {none}~ {now}, G : {name} ?s{holes} ?y |- _ => {refute}\n",
                now = of("?s")
            ));
            continue;
        }
        let now = format!("{name} ?s{holes}");
        if count > 0 {
            let bound = binders.join(" ");
            out.push_str(&format!(
                "  | H : forall {bound}, {name} ?s {bound} = _ |- context [{now}] => rewrite (H{at})\n  \
                 | H : forall {bound}, {name} ?s {bound} = _, G : context [{now}] |- _ => rewrite (H{at}) in G\n"
            ));
        }
        out.push_str(&format!(
            "  | H : {now} = _ |- context [{now}] => rewrite H\n  \
             | H : {now} = _, G : context [{now}] |- _ => rewrite H in G\n"
        ));
    }
    out.push_str("  end.\n");
    out
}

/// The definitions that the case split unfolds, each before those it uses: the programs, and the
/// statements on the state that have no witness to find.
fn programs(proof: &Proof<'_>) -> Vec<String> {
    let mut names = Vec::new();
    let definitions = &proof.translation.invariant.schema.definitions;
    let mut folded: Vec<&Definition> = Vec::new();
    for definition in definitions {
        let is_folded = is_opaque(definition)
            || definition.of_state
                && (matches!(definition.body, Body::Set(..))
                    || searches(definition)
                    || folded.iter().any(|known| definition.mentions(&known.name)));
        if is_folded {
            folded.push(definition);
        } else {
            names.push(definition.name.clone());
        }
    }
    names.reverse();
    names.push("upd".to_owned());
    if proof.translation.cluster.is_some() {
        names.extend(["of_message", "to_of"].map(str::to_owned));
    }
    names
}

/// Whether `definition` states that something exists.
fn searches(definition: &Definition) -> bool {
    definition.any(&|term| {
        matches!(
            term,
            Term::Exists(..) | Term::ExistsOf(..) | Term::Majority(..) | Term::Card(..)
        )
    })
}

/// The predicates that say what the values of a type are, and the numbers they name.
fn domains(proof: &Proof<'_>) -> Vec<String> {
    let records = proof.translation.invariant.schema.records.iter();
    let mut names: Vec<String> = records.map(|record| format!("{}OK", record.name)).collect();
    names.push("MessageOK".to_owned());
    names.reverse();
    let definitions = proof.translation.invariant.schema.definitions.iter();
    let numbers = definitions
        .filter(|item| item.parameters.is_empty() && !item.of_state && item.result == Ty::Int);
    names.extend(numbers.map(|item| item.name.clone()));
    names
}

/// The rewriting of the constants to which the assumptions give a value.
fn fixed(proof: &Proof<'_>) -> String {
    let mut out = String::new();
    for assumption in &proof.translation.assumptions {
        let constant = if let Term::Eq(_, term, _) | Term::Not(term) = assumption {
            term
        } else {
            assumption
        };
        if matches!(constant, Term::Name(_)) {
            let held = proof.printer.proposition(assumption).doc.render(0, 0);
            out.push_str(&format!(
                "  try match goal with H : {held} |- _ => rewrite H in * end;\n"
            ));
        }
    }
    out
}
