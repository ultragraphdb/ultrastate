\* SPDX-License-Identifier: Apache-2.0
---- MODULE Lets ----
(* LET definitions: each arm of Step one way of using them. A definition without parameters is
   computed once before its IN body, or before the branch of it that uses it twice or more, when
   that evaluates it anyway or no fallback can run in it, unless one other bound definition
   alone reads it. A definition with parameters called twice
   or more is a closure. *)
EXTENDS Integers

Mode == {"idle", "busy"}
Node == [q : SUBSET (0..3), n : 0..3, v : -8..40, mode : Mode]
Message == [tag : {"Add"}, p : 0..3] \cup [tag : {"Count"}, n : 0..3]
             \cup [tag : {"Once", "Twice", "Branch", "Guard", "Quant", "Nested", "Pair",
                          "Closure", "Param", "Witness", "Hide", "Mode", "Fn", "Lazy",
                          "Chain", "Sets", "Lit", "Over", "Nest", "Place", "Else", "Split",
                          "Olds", "Met", "Tagged", "Other"}, l : 0..3]
Event == Message

InitNode(p) == [q |-> {}, n |-> 0, v |-> 0, mode |-> "idle"]
Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* A LET around the CASE of a function, each arm of which becomes a function: bound in the arm
\* and in the OTHER that use it twice.
Pick(s, e) ==
  LET w == CHOOSE x \in 0..3 : x \in s.q \/ x = 3
  IN  CASE e.tag = "Tagged" -> w + w
        [] OTHER -> w * w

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
    \* Uses in the branches of an IF alone, of a sum, in which no fallback can run: bound.
    [] e.tag = "Branch" ->
         LET a == s.n + e.l
         IN  IF e.l > 1 THEN Quiet([s EXCEPT !.v = a]) ELSE Quiet([s EXCEPT !.v = a + 1])
    \* A use in the guard: bound.
    [] e.tag = "Guard" ->
         LET a == s.n + e.l
         IN  IF a > 3 THEN Quiet([s EXCEPT !.v = a]) ELSE Quiet(s)
    \* Uses under a quantifier alone, of a sum: bound outside its closure.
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
    \* A definition with a parameter called twice: a closure.
    [] e.tag = "Param" ->
         LET f(y) == y + s.n
         IN  Quiet([s EXCEPT !.v = f(e.l) + f(1)])
    \* Bound before the IF, the CHOOSE would run where it has no witness; in the THEN, which the
    \* guard leads to after it evaluated the CHOOSE, it is bound.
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
    \* A closure called with arguments of different ranges and under a quantifier, reading a
    \* bound definition.
    [] e.tag = "Fn" ->
         LET a == s.n + e.l
             g(x, y) == x * y + a
         IN  Quiet([s EXCEPT !.v = ((g(e.l, 2) + g(s.n, 1)) % 20)
                                   + (IF \E z \in s.q : g(z, 1) > 3 THEN 1 ELSE 0)])
    \* A closure called in the branches of an IF alone, whose first parameter its body does not
    \* read: the CHOOSE, without a witness on some nodes, is never evaluated.
    [] e.tag = "Lazy" ->
         LET h(w, k) == k + 1
         IN  Quiet([s EXCEPT !.v = IF e.l > 1 THEN h(CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l, e.l)
                                   ELSE h(0, s.n)])
    \* A definition read by one other bound definition alone, of the LET in its IN body: printed
    \* in that definition's value.
    [] e.tag = "Chain" ->
         LET a == s.n + e.l
         IN  LET b == a * 3
             IN  Quiet([s EXCEPT !.v = b + b])
    \* Closures called twice: with sets over different domains, and returning a set literal.
    \* Then two definitions that stay inlined: one whose result over both calls' arguments
    \* overflows where each call's does not, and one called with a call of itself, which falls
    \* outside the arguments it was printed for.
    [] e.tag = "Sets" ->
         LET c(t) == IF 1 \in t THEN 1 ELSE 0
         IN  Quiet([s EXCEPT !.v = c(s.q) + c({x \in 0..2 : x > e.l})])
    [] e.tag = "Lit" ->
         LET z(x) == {x}
         IN  Quiet([s EXCEPT !.v = IF 2 \in (z(e.l) \cup z(1)) THEN 1 ELSE 0])
    [] e.tag = "Over" ->
         LET w(x) == x * 40000
         IN  Quiet([s EXCEPT !.v = (w(0) * w(e.l * 10000)) % 8])
    [] e.tag = "Nest" ->
         LET f(x) == x + 1
         IN  Quiet([s EXCEPT !.v = IF f(f(e.l)) > 3 THEN 1 ELSE 0])
    \* A CHOOSE the THEN alone evaluates: bound there.
    [] e.tag = "Place" ->
         LET w == CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l
         IN  IF \E x \in 0..3 : x \in s.q /\ x >= e.l
             THEN Quiet([s EXCEPT !.v = w + w]) ELSE Quiet(s)
    \* A CHOOSE each branch of the ELSE uses once, and that a false condition evaluated: bound in
    \* the ELSE.
    [] e.tag = "Else" ->
         LET w == CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l
         IN  IF ~ (\E x \in 0..3 : x \in s.q /\ x >= e.l) \/ w < 1
             THEN Quiet(s)
             ELSE IF s.n > 1 THEN Quiet([s EXCEPT !.v = w]) ELSE Quiet([s EXCEPT !.v = w + 1])
    \* A CHOOSE with a witness in two of three branches, each of which uses it once: inlined.
    [] e.tag = "Split" ->
         LET w == CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l
             some == \E x \in 0..3 : x \in s.q /\ x >= e.l
         IN  IF s.n > 1 /\ some THEN Quiet([s EXCEPT !.v = w])
             ELSE IF some THEN Quiet([s EXCEPT !.v = w + 1]) ELSE Quiet(s)
    \* A CHOOSE each branch of the THEN uses once, and that a true condition evaluated: bound in
    \* the THEN.
    [] e.tag = "Met" ->
         LET w == CHOOSE x \in 0..3 : x \in s.q /\ x >= e.l
         IN  IF (\E x \in 0..3 : x \in s.q /\ x >= e.l) /\ w >= 1
             THEN IF s.n > 1 THEN Quiet([s EXCEPT !.v = w]) ELSE Quiet([s EXCEPT !.v = w + 1])
             ELSE Quiet(s)
    [] e.tag = "Tagged" -> Quiet([s EXCEPT !.v = Pick(s, e)])
    [] e.tag = "Other" -> Quiet([s EXCEPT !.v = Pick(s, e)])
    \* Two updates of one EXCEPT that read the old value.
    [] e.tag = "Olds" -> Quiet([s EXCEPT !.n = (@ + e.l) % 4, !.v = @ + e.l])

\* Not reached by Step: comments and parentheses around an IN body, and a LET in it.
Shapes(k) ==
  LET u == k + 1  (* a comment *)
      w == (u * 2)
  IN  \* a line comment
      ((u + w) * (LET z == u IN z + z))

\* Not reached by Step: a definition only a later one reads, a set a local holds, a sum of
\* literals printed at each use, and two updates at a key, each of which reads the old value.
Chain(k) ==
  LET a1 == k + 1
      b1 == a1 * 2
  IN  b1 + b1
Keyed(k) == [[i \in 0..3 |-> k] EXCEPT ![0] = @ + 1, ![1] = @ + 2]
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
          "Witness", "Hide", "Mode", "Fn", "Lazy", "Chain", "Sets", "Lit", "Over", "Nest",
          "Place", "Else", "Split", "Olds", "Met", "Tagged", "Other">>
Ev(j) == [tag |-> Tags[(j \div 4) + 1], l |-> j % 4]
Outcome(o) == <<o.node.q, o.node.n, o.node.v, o.node.mode = "busy", o.out # <<>>>>
Expected == [k \in 0..6655 |-> Outcome(Step(St(k \div 104), Ev(k % 104)))]
====
