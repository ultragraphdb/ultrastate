----------------------- MODULE ParliamentAssumptions ------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A model of the assumption the Parliament's proofs rest on. tla-rs       *)
(* evaluates it where ParliamentMajorities states it.                      *)
(***************************************************************************)
EXTENDS ParliamentMajorities

\* One state is enough to evaluate an assumption.
Stay == UNCHANGED vars
=============================================================================
