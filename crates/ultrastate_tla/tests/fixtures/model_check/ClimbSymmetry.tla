\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClimbSymmetry ----
(* Climb under a symmetry, of values no state holds. *)
EXTENDS Climb, TLC
CONSTANT Ids
Swaps == Permutations(Ids)
====
