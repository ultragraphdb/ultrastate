\* SPDX-License-Identifier: Apache-2.0
------------------------------- MODULE Table -------------------------------
\* A table that holds one deadline per slot: a single state machine, without a cluster. The time
\* MaxTime stands for no deadline. The node caches the earliest deadline, and `fresh` says whether
\* the cache is current.
EXTENDS Integers

CONSTANTS MaxSlots, MaxTime

Slot == 0..(MaxSlots - 1)
Size == 0..MaxSlots
Time == 0..MaxTime

Node == [at : [Slot -> Time], size : Size, first : Time, fresh : BOOLEAN]
Message == [tag : {"Due"}, slot : Slot] \cup [tag : {"First"}, time : Time]
LocalEvent ==
  [tag : {"Open"}, n : Size] \cup [tag : {"Set"}, slot : Slot, time : Time]
    \cup [tag : {"Clear"}, slot : Slot] \cup [tag : {"Earliest"}]
    \cup [tag : {"NextDue"}, now : Time]
Event == LocalEvent

InitNode == [at |-> [i \in Slot |-> MaxTime], size |-> 0, first |-> MaxTime, fresh |-> TRUE]

Quiet(s) == [node |-> s, out |-> <<>>]
IsDue(s, i, now) == i < s.size /\ s.at[i] < MaxTime /\ s.at[i] <= now
First(s) == s.at[CHOOSE i \in Slot : \A j \in Slot : s.at[i] <= s.at[j]]
Tell(s, time) == [node |-> s, out |-> <<[tag |-> "First", time |-> time]>>]

Step(s, e) ==
  CASE e.tag = "Open" -> Quiet(IF s.size = 0 THEN [s EXCEPT !.size = e.n] ELSE s)
    [] e.tag = "Set" ->
         IF e.slot < s.size
         THEN Quiet([s EXCEPT !.at[e.slot] = e.time, !.fresh = FALSE])
         ELSE Quiet(s)
    [] e.tag = "Clear" -> Quiet([s EXCEPT !.at[e.slot] = MaxTime, !.fresh = FALSE])
    [] e.tag = "Earliest" ->
         IF s.fresh
         THEN Tell(s, s.first)
         ELSE Tell([s EXCEPT !.first = First(s), !.fresh = TRUE], First(s))
    [] e.tag = "NextDue" ->
         IF \E i \in Slot : IsDue(s, i, e.now)
         THEN [node |-> s,
               out |-> <<[tag |-> "Due", slot |-> CHOOSE i \in Slot : IsDue(s, i, e.now)]>>]
         ELSE Quiet(s)
=============================================================================
