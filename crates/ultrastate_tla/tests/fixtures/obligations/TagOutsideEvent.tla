\* SPDX-License-Identifier: Apache-2.0
---- MODULE TagOutsideEvent ----
EXTENDS ObligationBase
Step(s, e) == CASE e.tag = "Go" -> Quiet(s)
                [] e.tag = "Stop" -> Quiet(s)
                [] e.tag = "Note" -> Quiet(s)
                [] e.tag = "Jump" -> Quiet(s)
====
