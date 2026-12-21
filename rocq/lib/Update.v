(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
(* Function update, TLA+'s [f EXCEPT ![k] = v], for any value type. *)
From Stdlib Require Import ZArith.
Open Scope Z_scope.

Definition upd {A : Type} (f : Z -> A) (k : Z) (v : A) (q : Z) : A := if q =? k then v else f q.
