\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClimbHigh ----
(* Climb with the property that the counter stays below Top, which it does not. *)
EXTENDS Climb
AlwaysLow == [](count < Top)
====
