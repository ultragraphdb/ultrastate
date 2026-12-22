(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Two grants that a client may act on are both the holder's. *)
From Stdlib Require Import ZArith Lia.
From Proof Require Import Spec Inv.
Open Scope Z_scope.

Lemma P_OneHolder : forall C : Constants, Assumptions -> forall st, Invariant st -> OneHolder st.
Proof.
  intros C _ st [_ [_ HC]] g h [Hg [k Hk]] [Hh [l Hl]].
  specialize (HC g Hg) as Cg. specialize (HC h Hh) as Ch. lia.
Qed.
