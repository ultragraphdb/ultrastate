------------------------- MODULE RaftReadsConstants --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What the proofs about RaftReads assume of its constants, apart from     *)
(* TLAPS's library, so that tla-rs can evaluate it.                        *)
(***************************************************************************)
EXTENDS RaftReads

\* What the proofs assume of the constants.
ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxTerm \in Nat
                    /\ MaxIndex \in Nat
                    /\ MaxRead \in Nat
                    /\ Buggy = FALSE

=============================================================================
