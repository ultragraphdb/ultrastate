\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE MixedRefine ----
(* MixedCluster with OnlyInit, Shadow's initial predicate alone, which states no refinement of
   Shadow: MixedCluster's network changes. *)
EXTENDS MixedCluster
S == INSTANCE Shadow
OnlyInit == S!Init
====
