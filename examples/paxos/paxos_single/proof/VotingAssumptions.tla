------------------------- MODULE VotingAssumptions --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A model of the assumption VotingProof rests on: three acceptors and     *)
(* their majorities. tla-rs evaluates it where Voting states it.           *)
(***************************************************************************)
EXTENDS Voting

\* One state is enough to evaluate an assumption.
Stay == UNCHANGED <<votes, maxBal>>
=============================================================================
