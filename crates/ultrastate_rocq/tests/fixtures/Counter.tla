------------------------------- MODULE Counter --------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* One machine without a network, which the translation refuses.           *)
(***************************************************************************)
EXTENDS Integers

CONSTANTS Max

VARIABLES x

TypeOK == x \in 0..Max
Init == x = 0
Next == x < Max /\ x' = x + 1
Holds == TypeOK /\ x >= 0
=============================================================================
