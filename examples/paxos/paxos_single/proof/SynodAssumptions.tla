-------------------------- MODULE SynodAssumptions --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A model of the assumption the Synod's proofs rest on. tla-rs evaluates it *)
(* where SynodMajorities states it.                                        *)
(***************************************************************************)
EXTENDS SynodMajorities

\* One state is enough to evaluate an assumption.
Stay == UNCHANGED vars
=============================================================================
