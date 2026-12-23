// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Kind, Proof, head, lemma};

/// `Safety.v`: the invariant holds in every reachable state, and so do the properties.
pub(super) fn text(proof: &Proof<'_>, lemmas: &[String]) -> String {
    let mut imports = vec!["Spec", "Terms", "Inv"];
    imports.extend(proof.names());
    imports.extend(lemmas.iter().map(String::as_str));
    let mut out = head(&imports);
    out.push_str(
        "Section Safety.\nContext {C : Constants}.\nHypothesis HA : Assumptions.\n\
         Lemma init_inv : forall st, Init st -> Invariant st.\n\
         Proof.\n  intros st H. unfold Invariant. conjuncts.\n",
    );
    for conjunct in proof.conjuncts() {
        out.push_str(&format!(
            "  - apply ({} C HA st H).\n",
            lemma::initial(conjunct)
        ));
    }
    out.push_str("Qed.\n");
    for kind in &proof.kinds {
        out.push_str(&step(proof, kind));
    }
    out.push_str(&next(proof));
    out.push_str("End Safety.\n");
    for property in &proof.translation.properties {
        out.push_str(&format!(
            "\nTheorem {property}_safe : forall C : Constants, Assumptions ->\n  \
             forall st, Reachable Init Next st -> {property} st.\n\
             Proof.\n  intros C HA st HR.\n  \
             apply (reach_inv Init Next Invariant (init_inv HA) (next_inv HA)) in HR.\n  \
             exact ({} C HA st HR).\nQed.\n",
            lemma::implied(property)
        ));
    }
    out
}

/// Steps of the kind `kind` keep the invariant.
fn step(proof: &Proof<'_>, kind: &Kind) -> String {
    let args = &kind.args;
    let known = if kind.premises.len() > 1 {
        "Hp He"
    } else {
        "He"
    };
    let mut out = format!(
        "Lemma step_{} : forall st st'{args},\n  \
         Invariant st -> {} -> {} st st' -> Invariant st'.\n\
         Proof.\n  intros st st'{args} H {known} HM. pose proof H as HI. unfold Invariant in H.\n  \
         apart H. unfold Invariant. conjuncts.\n",
        kind.name,
        kind.premises.join(" -> "),
        kind.step
    );
    for conjunct in proof.conjuncts() {
        let name = lemma::kept(conjunct, kind);
        out.push_str(&format!(
            "  - eapply ({name} C HA st st'{args}); eassumption.\n"
        ));
    }
    out.push_str("Qed.\n");
    out
}

const NEXT: &str = "\
Lemma next_inv : forall st st', Invariant st -> Next st st' -> Invariant st'.
Proof.
";

/// Every step keeps the invariant.
fn next(proof: &Proof<'_>) -> String {
    let mut out = NEXT.to_owned();
    if proof.translation.cluster.is_none() {
        out.push_str("  intros st st' HI [e [He HT]]. destruct e; simpl in He.\n");
        for kind in &proof.kinds {
            out.push_str(&format!(
                "  - eapply (step_{} st st'); eassumption.\n",
                kind.name
            ));
        }
        out.push_str("Qed.\n");
        return out;
    }
    out.push_str(
        "  intros st st' HI [p [Hp [[e [He HT]] | [m [Hm [Ht HT]]]]]]; apply take_moves in HT.\n  \
         - destruct e; simpl in He; try contradiction.\n",
    );
    let used = |kind: &Kind| format!("    + eapply (step_{} st st' p); eassumption.\n", kind.name);
    let (arrivals, local): (Vec<&Kind>, Vec<&Kind>) =
        proof.kinds.iter().partition(|kind| kind.is_arrival);
    out.extend(local.into_iter().map(used));
    out.push_str("  - destruct m; simpl in Ht; subst; simpl in HT.\n");
    out.extend(arrivals.into_iter().map(used));
    out.push_str("Qed.\n");
    out
}
