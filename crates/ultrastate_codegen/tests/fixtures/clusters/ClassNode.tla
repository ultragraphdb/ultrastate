\* SPDX-License-Identifier: Apache-2.0
---- MODULE ClassNode ----
(* A node whose arm Raise reads more values of votes than its obligations list: they abstract
   Top(s), and the check crate compares the arm on every value of votes. *)
EXTENDS Integers
Id == 0..1
Slot == 0..3
Vote == 0..9
Node == [me : Id, level : Vote, votes : [Slot -> Vote], raised : BOOLEAN]
Message == [tag : {"Cast"}, to : Id, at : Slot, v : Vote]
LocalEvent == [tag : {"Raise"}, d : 0..109] \cup [tag : {"Share"}, to : Id]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, level |-> 0, votes |-> [i \in Slot |-> 0], raised |-> FALSE]
Quiet(s) == [node |-> s, out |-> <<>>]
Top(s) == CHOOSE v \in Vote : /\ \E i \in Slot : s.votes[i] = v
                             /\ \A i \in Slot : s.votes[i] <= v
Step(s, e) ==
  CASE e.tag = "Raise" ->
         IF e.d % 10 <= Top(s) THEN Quiet([s EXCEPT !.level = Top(s), !.raised = TRUE])
         ELSE Quiet(s)
    [] e.tag = "Share" ->
         [node |-> s, out |-> <<[tag |-> "Cast", to |-> e.to, at |-> s.me, v |-> s.level]>>]
    [] e.tag = "Cast" -> Quiet([s EXCEPT !.votes[e.at] = e.v])
====
