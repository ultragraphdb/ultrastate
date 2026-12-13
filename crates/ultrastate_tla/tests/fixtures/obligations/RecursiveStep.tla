\* SPDX-License-Identifier: Apache-2.0
---- MODULE RecursiveStep ----
EXTENDS ObligationBase
RECURSIVE Loop(_)
Loop(t) == IF t.x = 0 THEN Quiet(t) ELSE Loop([t EXCEPT !.x = 0])
Step(s, e) == CASE e.tag = "Go" -> Loop(s)
                [] e.tag = "Stop" -> Quiet(s)
                [] e.tag = "Note" -> Quiet(s)
====
