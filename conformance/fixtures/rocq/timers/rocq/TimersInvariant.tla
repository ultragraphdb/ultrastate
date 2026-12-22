--------------------------- MODULE TimersInvariant ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The behaviour of the table under any sequence of events, its property   *)
(* and the inductive invariant, from which its Rocq proof is generated.    *)
(***************************************************************************)
EXTENDS Timers

ASSUME Constants == /\ Slots \in Nat \ {0}
                    /\ MaxTime \in Nat

VARIABLE table

TypeOK == table \in Node
Init == table = InitNode
Next == \E e \in Event : table' = Step(table, e).node

\* No deadline passes unnoticed: none is before the remembered one.
NoneEarlier == \A x \in Slot : table.first <= table.due[x]

\* A loop that sleeps until a fresh first deadline wakes for some slot, and no
\* slot has to wait for it.
FirstIsEarliest ==
  table.fresh => /\ \E x \in Slot : table.due[x] = table.first
                 /\ \A x \in Slot : table.first <= table.due[x]

Inv == /\ TypeOK
       /\ NoneEarlier
       /\ table.fresh => \E x \in Slot : table.due[x] = table.first
=============================================================================
