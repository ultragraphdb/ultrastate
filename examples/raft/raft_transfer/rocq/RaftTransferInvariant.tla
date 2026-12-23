------------------------ MODULE RaftTransferInvariant ------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of RaftTransferCluster, from which its Rocq     *)
(* proof is generated, and what the proof assumes of the constants.        *)
(***************************************************************************)
EXTENDS RaftTransferCluster

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxTerm \in Nat
                    /\ Buggy = FALSE

\* A message to stand speaks of a server that held the leader's log.
Inv == /\ TypeOK
       /\ \A p \in Server : nodes[p].me = p
       /\ EndsWithItsTerm
       /\ StandsWhenReady
       /\ \A m \in net : <<m.term, m.to>> \in held
=============================================================================
