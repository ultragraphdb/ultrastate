\* SPDX-License-Identifier: Apache-2.0
---- MODULE ArmWithoutTag ----
EXTENDS ObligationBase
\* A literal on the left is a tag; a membership test is not.
Step(s, e) == CASE "Go" = e.tag -> Quiet(s)
                [] e.tag \in {"Stop"} -> Quiet(s)
                [] e.tag = "Note" -> Quiet(s)
====
