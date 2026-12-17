-------------------- MODULE MCRaftSessionsClusterControl ---------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The model of MCRaftSessionsClusterBuggy without the claims its bug      *)
(* violates, for the bug control of the check crate: the control must pass *)
(* against its own model, and fail against the one without the bug.        *)
(***************************************************************************)
EXTENDS RaftSessionsCluster
=============================================================================
