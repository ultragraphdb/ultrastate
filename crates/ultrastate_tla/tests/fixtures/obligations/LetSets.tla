\* SPDX-License-Identifier: Apache-2.0
---- MODULE LetSets ----
\* LET definitions whose bodies hold sets: F's and Low's read no frame around their own, the
\* others read Step's, the frame of an operator around them, or a LET definition.
EXTENDS Integers, FiniteSets
Node == [x : 0..1]
Message == [tag : {"Set"}, v : 0..1]
Event == Message
Quiet(s) == [node |-> s, out |-> <<>>]
Apply(Op(_), x) == Op(x)
Twice(Op(_)) == LET T == {Op(1)} IN T
Pass(Op(_)) == LET P == {Apply(Op, 1)} IN P
Step(s, e) ==
  LET F == [y \in 0..1 |-> y]
      Low == {y \in 0..1 : y < 1}
      G == [y \in 0..e.v |-> y]
      H == {F[1]}
      K == {Apply(LAMBDA z : z, 1)}
  IN CASE e.tag = "Set" ->
       Quiet([s EXCEPT !.x = F[e.v] * G[0] * Cardinality(Low \cup H \cup K)
                             * Cardinality(Twice(LAMBDA z : z) \cup Pass(LAMBDA z : z))])
====
