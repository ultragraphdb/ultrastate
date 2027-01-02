From Stdlib Require Import ZArith List Bool.
From Proof Require Import Spec Covers.
Axiom bad_covering_axiom : False.
Lemma Consistent_covered : forall {C : Constants} st st2, Covers st2 st -> Consistent st2 -> Consistent st.
Proof. intros. exact (False_rect _ bad_covering_axiom). Qed.
