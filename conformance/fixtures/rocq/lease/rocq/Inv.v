(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* The inductive invariant. OneHolder alone is not inductive: it says nothing
   of how the grants relate to the server's deadline, which decides when the
   lease passes on. *)
From Stdlib Require Import ZArith.
From Proof Require Import Spec.
Open Scope Z_scope.

Section Invariant.
Context {C : Constants}.

(* Extending the lease never shortens it. *)
Definition DeadlineNear (st : State) : Prop :=
  deadline (server st) <= now (server st) + Duration.

(* A grant is the holder's and ends by the deadline, or it has ended on every
   client's clock. *)
Definition GrantsCovered (st : State) : Prop :=
  forall g, grants st g ->
    (client g = holder (server st) /\ until g <= deadline (server st)) \/
    until g + Drift <= now (server st).

Definition Invariant (st : State) : Prop := TypeOK st /\ DeadlineNear st /\ GrantsCovered st.
End Invariant.
