\* SPDX-License-Identifier: Apache-2.0
---- MODULE LetShapes ----
(* LET forms whose IN body the unit tests find and whose uses they count. Each definition's
   body is the IN body of its LET, which the resolved tree keeps in place of the LET. *)
EXTENDS Integers

\* Two definitions, comments and parentheses around the IN body, a LET inside it.
Shapes(k) ==
  LET u == k + 1  (* a comment *)
      w == (u * 2)
  IN  \* a line comment
      ((u + w) * (LET z == u IN z + z))

\* A LET whose IN body is a LET.
Chain(k) == LET a1 == k IN LET b1 == a1 IN a1 + b1

Id(y) == y

\* Each use evaluated whenever the IN body is.
Sure(f, r, k) ==
  LET x1 == k
  IN  <<[a |-> x1], f[x1], [b |-> x1].b, ~(x1 = 1), {x1} \cup {1}, x1 + 1, x1 => k,
        IF x1 THEN 1 ELSE 2, x1 /\ k, x1 \/ k, \E y \in 0..x1 : y = 1,
        CHOOSE y \in {x1} : y = 1, {y \in {x1} : y = 1}, [f EXCEPT ![x1] = 1],
        [r EXCEPT !.a = x1], <<x1>>, Id(x1), {y + 1 : y \in {x1}}>>

\* No use evaluated whenever the IN body is.
Unsure(f, r, e, k) ==
  LET x2 == k
      g(y) == y + 1
  IN  <<IF k THEN x2 ELSE 2, IF k THEN 1 ELSE x2, k /\ x2, k \/ x2, k => x2,
        \E y \in 0..3 : y = x2, \E y \in 0..3, z \in 0..x2 : TRUE, CHOOSE y \in 0..3 : y = x2,
        {y \in 0..3 : y = x2}, [y \in 0..3 |-> x2], [y \in 0..x2 |-> 1], [f EXCEPT ![1] = x2],
        [f EXCEPT ![0][x2] = 1], CASE e.tag = "A" -> x2 [] OTHER -> x2, g(x2), {x2 : y \in 0..3}>>

\* Uses through the body of another LET definition, called twice.
Through(k) ==
  LET x3 == k
      h(y) == y + x3
  IN  h(1) + h(2)

\* A recursive LET definition, whose body the count enters once.
Rec(k) ==
  LET x4 == k
      RECURSIVE r4(_)
      r4(n) == IF n = 0 THEN x4 ELSE r4(n - 1)
  IN  r4(2)
====
