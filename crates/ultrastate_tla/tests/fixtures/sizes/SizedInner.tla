\* SPDX-License-Identifier: Apache-2.0
---- MODULE SizedInner ----
EXTENDS Integers
CONSTANT Bound
Inner == {i \in 0..Bound : i > 0}
====
