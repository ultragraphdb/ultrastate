--------------------------- MODULE MCSynodCluster ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The model SynodCluster is checked in. MCBallot replaces Voting's        *)
(* Ballot (Nat) so that Voting's quantifiers range over a finite set.      *)
(***************************************************************************)
EXTENDS SynodCluster

MCBallot == 0..MaxBallot
=============================================================================
