From Stdlib Require Import ZArith List Bool.
From Proof Require Import Spec Covers.
Lemma Consistent_covered : forall {C : Constants} st st2, Covers st2 st -> Consistent st2 -> Consistent st.
Proof. Admitted.
