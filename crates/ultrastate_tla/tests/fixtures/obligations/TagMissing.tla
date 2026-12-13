\* SPDX-License-Identifier: Apache-2.0
---- MODULE TagMissing ----
EXTENDS ObligationBase
Step(s, e) == CASE e.tag = "Go" -> Quiet(s)
                [] e.tag = "Note" -> Quiet(s)
====
