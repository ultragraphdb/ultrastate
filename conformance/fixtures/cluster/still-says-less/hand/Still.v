From Proof Require Import Spec Covers.
Lemma Still_all : forall {C : Constants} st, StateOK st -> True.
Proof. intros; exact I. Qed.
