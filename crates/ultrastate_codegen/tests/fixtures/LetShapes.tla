\* SPDX-License-Identifier: Apache-2.0
---- MODULE LetShapes ----
(* LET forms whose IN body the unit tests find and whose uses they count. Each definition's
   body is the IN body of its LET, which the resolved tree keeps in place of the LET. *)
EXTENDS Integers, Sequences, FiniteSets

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

\* Conditions whose value decides whether they evaluated the definition.
Both(k, c) == LET x5 == k IN c /\ x5 = 1
Either(k, c) == LET x6 == k IN c \/ x6 = 1
Negated(k, c) == LET x7 == k IN ~ (c /\ x7 = 1)
Implied(k, c) == LET x8 == k IN c => x8 = 1
First(k, c) == LET x9 == k IN x9 = 1 /\ c

\* Whether a fallback may run in a value.
Twice(y) == y * 2
RECURSIVE Down(_)
Down(n) == IF n = 0 THEN 0 ELSE Down(n - 1)
Total(f, r, q, k) ==
  <<TRUE, 1, "a", k, <<>>, r.b, k + 1, k - 1, k * 2, -k, k < 1, k > 1, k <= 1, k >= 1, Len(q),
    Cardinality(r.s), k = 1, k # 1, ~ r.b, r.b => r.b, r.b <=> r.b, k \in r.s, k \notin r.s,
    r.s \subseteq r.t, r.s \cup r.t, r.s \cap r.t, r.s \ r.t, r.b /\ k = 1, r.b \/ k = 1,
    IF r.b THEN k ELSE 1, Twice(k), LET y1 == k + 1 IN y1 + y1>>
Partial(f, r, q, k) ==
  <<f[k], q[k], CHOOSE y \in r.s : y = k, [f EXCEPT ![k] = 1], [a |-> k], {k}, <<k>>,
    \E y \in r.s : y = k, {y \in r.s : y = k}, {y + 1 : y \in r.s}, [y \in 0..1 |-> k],
    Append(q, k), Head(q), Tail(q), k % 2, k \div 2, Down(k), f[k] + 1, f[k] = 1 /\ r.b,
    r.b \/ f[k] = 1, ~ (f[k] = 1), f[k].a, IF f[k] = 1 THEN 1 ELSE 2, IF r.b THEN f[k] ELSE 2,
    IF r.b THEN 2 ELSE f[k], Twice(f[k]), LET y2 == f[k] IN y2 + 1>>
====
