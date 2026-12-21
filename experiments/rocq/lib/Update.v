(* Function update, TLA+'s [f EXCEPT ![k] = v], for any value type. *)
From Stdlib Require Import ZArith.
Open Scope Z_scope.

Definition upd {A : Type} (f : Z -> A) (k : Z) (v : A) (q : Z) : A := if q =? k then v else f q.
