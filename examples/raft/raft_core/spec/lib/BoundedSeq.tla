----------------------------- MODULE BoundedSeq ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Sequences with a declared capacity, part of ultrastate. A spec copies   *)
(* this file unchanged into its lib/ folder. ultrastate_tla types BSeq by  *)
(* name and refuses a BSeq whose definition differs from this one.         *)
(***************************************************************************)
EXTENDS Naturals

\* The sequences over S of length at most n.
BSeq(S, n) == UNION {[1..k -> S] : k \in 0..n}
=============================================================================
