From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraCluster Require Import Covering.
From Proof Require Import Spec Covers.
Open Scope Z_scope.
Lemma HasMessage_covered : forall {C : Constants} st st2, Covers st2 st -> HasMessage st2 -> HasMessage st.
Proof. intros C st st2 [Hn [Hm Hh]] H. unfold HasMessage in *. covered_script Hn ltac:(unfold NodeEq in *). Qed.
