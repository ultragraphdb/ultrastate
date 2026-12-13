\* SPDX-License-Identifier: Apache-2.0
---- MODULE Lets ----
(* LET definitions: each arm of Step one way of using them. A definition without parameters that
   its IN body uses twice or more, one use evaluated whenever the body is, is computed once. *)
EXTENDS Integers

Mode == {"idle", "busy"}
Node == [q : SUBSET (0..3), n : 0..3, v : -8..40, mode : Mode]
Message == [tag : {"Add"}, p : 0..3] \cup [tag : {"Count"}, n : 0..3]
             \cup [tag : {"Once", "Twice", "Branch", "Guard", "Quant", "Nested", "Pair",
                          "Closure", "Param", "Witness", "Hide", "Mode"}, l : 0..3]
Event == Message

InitNode(p) == [q |-> {}, n |-> 0, v |-> 0, mode |-> "idle"]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Step(s, e) ==
  CASE e.tag = "Add" -> Quiet([s EXCEPT !.q = @ \cup {e.p}])
    [] e.tag = "Count" ->
         IF e.n = 3 THEN Send([s EXCEPT !.n = e.n], [tag |-> "Add", p |-> 0])
         ELSE Quiet([s EXCEPT !.n = e.n])
    \* One use: inlined.
    [] e.tag = "Once" ->
         LET a == s.n + e.l
         IN  Quiet([s EXCEPT !.v = a])
    \* Two uses, both evaluated: bound.
    [] e.tag = "Twice" ->
         LET a == s.n + e.l
         IN  Quiet([s EXCEPT !.v = a * a - a])
    \* Uses in the branches of an IF alone: inlined.
    [] e.tag = "Branch" ->
         LET a == s.n + e.l
         IN  IF e.l > 1 THEN Quiet([s EXCEPT !.v = a]) ELSE Quiet([s EXCEPT !.v = a + 1])
    \* A use in the guard: bound.
    [] e.tag = "Guard" ->
         LET a == s.n + e.l
         IN  IF a > 3 THEN Quiet([s EXCEPT !.v = a]) ELSE Quiet(s)
    \* Uses under a quantifier alone: inlined.
    [] e.tag = "Quant" ->
         LET a == s.n + e.l
         IN  Quiet([s EXCEPT !.v = IF \E x \in s.q : x + a = 4 \/ x = a THEN 1 ELSE 0])
    \* A LET in the IN body of another: both bound, the inner one reads the outer one.
    [] e.tag = "Nested" ->
         LET a == s.n + e.l
         IN  LET b == (a * 2)
             IN  Quiet([s EXCEPT !.v = b + b - a])
    \* Two definitions of one LET: the first bound, the second inlined.
    [] e.tag = "Pair" ->
         LET a == s.n + e.l  (* three times, once through c *)
             c == a + 1
         IN  Quiet([s EXCEPT !.v = a + c - a])
    \* A LET that reads the variable of the quantifier around it: bound inside the closure.
    [] e.tag = "Closure" ->
         Quiet([s EXCEPT !.v = IF \E x \in s.q : LET d == x + e.l IN d * d = 4 \/ d = 1
                               THEN 1 ELSE 0])
    \* A definition with a parameter: inlined at each call.
    [] e.tag = "Param" ->
         LET f(y) == y + s.n
         IN  Quiet([s EXCEPT !.v = f(e.l) + f(1)])
    \* Bound before the IF, the CHOOSE would run where it has no witness.
    [] e.tag = "Witness" ->
         LET w == CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l
         IN  Quiet([s EXCEPT !.v = IF (\E x \in 0..3 : x \in s.q /\ x >= e.l) /\ w >= 1
                                   THEN w + w ELSE -1])
    \* Locals named after a function the body calls and after a Rust keyword.
    [] e.tag = "Hide" ->
         LET quiet == s.n + e.l
             type == s.n * 2
         IN  Quiet([s EXCEPT !.v = quiet + quiet + type + type])
    \* A string, whose enum only the use fixes: inlined.
    [] e.tag = "Mode" ->
         LET b == "busy"
         IN  Quiet([s EXCEPT !.mode = IF s.mode = b THEN "idle" ELSE b])

\* Not reached by Step: comments and parentheses around an IN body, and a LET in it.
Shapes(k) ==
  LET u == k + 1  (* a comment *)
      w == (u * 2)
  IN  \* a line comment
      ((u + w) * (LET z == u IN z + z))

\* Not reached by Step: a definition only a later one reads, and values whose type or form a
\* binding would change.
Chain(k) ==
  LET a1 == k + 1
      b1 == a1 * 2
  IN  b1 + b1
Unbound(k) ==
  LET t == {k % 4}
      c == 1 + 2
  IN  t \cup t = {c + c}

\* Every node Add and Count make, in the order m + 16 * n, and every other event, in the order
\* 4 * tag + l; Expected holds what Step makes of each pair.
Pow2 == <<1, 2, 4, 8>>
Q(m) == {p \in 0..3 : (m \div Pow2[p + 1]) % 2 = 1}
St(i) == [q |-> Q(i % 16), n |-> i \div 16, v |-> 0, mode |-> "idle"]
Tags == <<"Once", "Twice", "Branch", "Guard", "Quant", "Nested", "Pair", "Closure", "Param",
          "Witness", "Hide", "Mode">>
Ev(j) == [tag |-> Tags[(j \div 4) + 1], l |-> j % 4]
Outcome(o) == <<o.node.q, o.node.n, o.node.v, o.node.mode = "busy", o.out # <<>>>>
Expected == [k \in 0..3071 |-> Outcome(Step(St(k \div 48), Ev(k % 48)))]
====
