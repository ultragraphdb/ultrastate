------------------------------- MODULE Timers -------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A table of timers, one for each slot, that an event loop asks how long  *)
(* it may sleep. The table remembers the earliest deadline, so that it     *)
(* searches the slots only after a change that may have moved it.          *)
(***************************************************************************)
EXTENDS Integers

CONSTANTS Slots, MaxTime

Slot == 0..(Slots - 1)
Time == 0..MaxTime
\* The deadline of a slot without one: later than every time.
Never == MaxTime + 1
Deadline == 0..Never

\* The deadline of each slot. While fresh, first is the earliest of them; at
\* any time none is before it.
Node == [due : [Slot -> Deadline], first : Deadline, fresh : BOOLEAN]

\* The timer of slot has expired.
Message == [tag : {"Expired"}, slot : Slot]

\* Arm and Disarm set and remove a deadline; Expire says that it is now.
Event == [tag : {"Arm"}, slot : Slot, time : Time]
    \cup [tag : {"Disarm"}, slot : Slot]
    \cup [tag : {"Expire"}, now : Time]

InitNode == [due |-> [s \in Slot |-> Never], first |-> Never, fresh |-> TRUE]

\* The least deadline of s.
Earliest(s) ==
  CHOOSE t \in Deadline : /\ \E x \in Slot : s.due[x] = t
                          /\ \A x \in Slot : t <= s.due[x]

\* Whether every deadline of s is after now.
AllAhead(s, now) == \A x \in Slot : now < s.due[x]

\* The first slot of s whose deadline is not after now.
Overdue(s, now) ==
  CHOOSE x \in Slot : s.due[x] <= now /\ \A y \in Slot : y < x => now < s.due[y]

Quiet(s) == [node |-> s, out |-> <<>>]

Armed(s, x, t) ==
  Quiet([s EXCEPT !.due[x] = t,
                  !.first = IF t < s.first THEN t ELSE s.first,
                  !.fresh = s.fresh /\ (t <= s.first \/ s.due[x] # s.first)])

Disarmed(s, x) ==
  Quiet([s EXCEPT !.due[x] = Never,
                  !.fresh = s.fresh /\ (s.due[x] = Never \/ s.due[x] # s.first)])

\* Takes one slot whose deadline has passed, if there is one. In a reachable
\* state AllAhead decides nothing, as first is then the earliest deadline; it
\* gives the step a value in the others.
AtTime(s, now) ==
  LET first == IF s.fresh THEN s.first ELSE Earliest(s)
      x == Overdue(s, now)
  IN  IF now < first \/ AllAhead(s, now)
      THEN Quiet([s EXCEPT !.first = first, !.fresh = TRUE])
      ELSE [node |-> [s EXCEPT !.due[x] = Never, !.first = first, !.fresh = FALSE],
            out |-> <<[tag |-> "Expired", slot |-> x]>>]

Step(s, e) ==
  CASE e.tag = "Arm" -> Armed(s, e.slot, e.time)
    [] e.tag = "Disarm" -> Disarmed(s, e.slot)
    [] e.tag = "Expire" -> AtTime(s, e.now)
=============================================================================
