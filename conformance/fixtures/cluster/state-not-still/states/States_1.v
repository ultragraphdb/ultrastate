(* state inside StateXOK but stillX = false *)
From Stdlib Require Import ZArith List Bool.
From UltraCluster Require Import Compare Written.
From Proof Require Import Spec Exec Text.
Open Scope Z_scope.

Definition n1' : Node := (mkNode 0 2 (-1)).
Definition n2' : Node := (mkNode 1 0 (-1)).
Definition m1' : Message := (Full 0 0).
Definition w1' : L2' := (C2' m1' N2').
Definition h1' := N3'.
Definition c1' : Cases' := (Case (state' n1' (C1' n2' N1') w1' h1') NoMore' (Truth true (Truth true Told)) Done).
Definition cases' : list Cases' := (cons c1' nil).

Lemma states_agree : compare' cases' = Agree 1 0.
Proof. computed_once. Qed.
Print Assumptions states_agree.
