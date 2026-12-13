\* SPDX-License-Identifier: Apache-2.0
---- MODULE OtherArm ----
EXTENDS ObligationBase
Step(s, e) == CASE e.tag = "Go" -> Quiet(s)
                [] e.tag = "Stop" -> Quiet(s)
                [] e.tag = "Note" -> Quiet(s)
                [] OTHER -> Quiet(s)
====
