--------------------------- MODULE CounterInvariant ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of CounterCluster.                              *)
(***************************************************************************)
EXTENDS CounterCluster

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ Max \in Nat

Inv == /\ TypeOK
       /\ \A p \in Server : nodes[p].me = p
       /\ HeardOfFull
       /\ FullIsFull
       /\ \A m \in net : nodes[m.from].count = Max
=============================================================================
