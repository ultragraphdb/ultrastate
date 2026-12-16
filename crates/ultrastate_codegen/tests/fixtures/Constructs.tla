\* SPDX-License-Identifier: Apache-2.0
---- MODULE Constructs ----
(* A node that uses each construct of TLA-core the printer handles. *)
EXTENDS Integers, FiniteSets
CONSTANTS K, Strict

Slot == 0..(K - 1)
Level == 0..3
NoLevel == -1
OptLevel == Level \cup {NoLevel}
Mode == {"off", "on"}

Node == [id : Slot, mode : Mode, level : OptLevel, seen : SUBSET Slot,
         marks : [Slot -> BOOLEAN], flag : BOOLEAN]

Message == [tag : {"Ping"}, to : Slot, l : Level]
      \cup [tag : {"Ack"}, to : Slot]

LocalEvent == [tag : {"Raise"}, l : Level]
         \cup [tag : {"Merge"}, q : SUBSET Slot]
         \cup [tag : {"Reset"}]

Event == LocalEvent \cup Message

InitNode(p) == [id |-> p, mode |-> "off", level |-> NoLevel, seen |-> {},
                marks |-> [y \in Slot |-> FALSE], flag |-> FALSE]

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

Least(q) == CHOOSE y \in Slot : y \in q /\ \A z \in Slot : z \in q => y <= z
Halve(l) == l \div 2

Step(s, e) ==
  CASE e.tag = "Raise" ->
         LET next == (s.level + e.l) % 4
         IN  IF \A y \in Slot : ~ s.marks[y]
             THEN Quiet([s EXCEPT !.level = next, !.mode = "on"])
             ELSE Quiet(s)
    [] e.tag = "Merge" ->
         IF e.q # {} /\ e.q \cap s.seen = {}
         THEN Quiet([s EXCEPT !.seen = @ \cup e.q, !.marks[Least(e.q)] = TRUE])
         ELSE Quiet(s)
    [] e.tag = "Reset" ->
         Quiet([s EXCEPT !.seen = s.seen \ {s.id}, !.flag = IF Strict THEN s.flag ELSE ~ s.flag,
                         !.level = IF Strict \/ TRUE THEN NoLevel ELSE s.level])
    [] e.tag = "Ping" ->
         IF (Strict \/ e.l > Halve(3)) /\ \E y \in s.seen : y = e.to
         THEN Send(s, [tag |-> "Ack", to |-> s.id])
         ELSE Quiet(s)
    [] e.tag = "Ack" -> Quiet(IF Cardinality(s.seen) = K THEN [s EXCEPT !.mode = "off"] ELSE s)

\* The events the tests apply, and what Step makes of them from two states.
Probes == <<[tag |-> "Raise", l |-> 3], [tag |-> "Merge", q |-> {1}], [tag |-> "Reset"],
            [tag |-> "Ping", to |-> 0, l |-> 3], [tag |-> "Ack", to |-> 0]>>
Outcome(o) == <<o.node.level, o.node.mode, o.node.seen, o.node.flag, o.out # <<>>>>
Fresh == [i \in 1..5 |-> Outcome(Step(InitNode(0), Probes[i]))]
Merged == [i \in 1..5 |->
             Outcome(Step(Step(InitNode(1), [tag |-> "Merge", q |-> {0, 1}]).node, Probes[i]))]

====
