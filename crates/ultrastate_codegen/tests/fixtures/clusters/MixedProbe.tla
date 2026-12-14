\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE MixedProbe ----
(* MixedCluster under Spec2, whose next-state relation drops every step that clears a flag:
   it reaches every state of Next, so the distinct states agree, but it takes fewer steps. *)
EXTENDS MixedCluster
Unflip == \E p \in Id, x \in Id : nodes[p].flags[x] /\ ~ nodes'[p].flags[x]
Spec2 == Init /\ [][Next /\ ~ Unflip]_<<nodes, net>>
NoUnflip == [][~ Unflip]_<<nodes, net>>
====
