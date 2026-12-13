\* SPDX-License-Identifier: Apache-2.0
---- MODULE SubsetDomain ----
\* The subsets of 10^8 functions: past 2^128 values.
EXTENDS Integers
Node == [w : SUBSET [0..7 -> 0..9], g : 0..1]
Message == [tag : {"Note"}, v : 0..1]
Event == [tag : {"Go"}] \cup Message
Quiet(s) == [node |-> s, out |-> <<>>]
Step(s, e) ==
  CASE e.tag = "Go" -> Quiet(s)
    [] e.tag = "Note" -> Quiet(s)
====
