\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
---- MODULE Shadow ----
(* A specification whose network never changes. *)
EXTENDS Integers
VARIABLES nodes, net
Init == net = {}
Next == net' = net
Spec == Init /\ [][Next]_net
====
