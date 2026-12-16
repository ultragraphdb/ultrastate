----------------------------- MODULE RaftCluster ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* N servers of RaftServer and the network between them.                   *)
(*                                                                         *)
(* net holds every message ever sent; a message is delivered by taking it  *)
(* from net, which keeps it. That models loss (never delivered),           *)
(* duplication and reordering, and so an RPC's retry. A crash is the       *)
(* server's Restart.                                                       *)
(*                                                                         *)
(* Four history variables hold what Figure 3 speaks of and a server does   *)
(* not keep:                                                               *)
(* - elected: each <<term, server>> that became leader;                    *)
(* - inherited: each entry in a leader's log at its election, as           *)
(*   <<the leader's term, index, the entry's term, its command>>;          *)
(* - committed: each committed entry, as <<index, the term it was          *)
(*   committed in, the entry's term, its command>>. An entry is committed  *)
(*   once the leader of its term has replicated it on a majority, and with *)
(*   it every entry before it (section 5.3), whether or not that leader    *)
(*   learns of it;                                                         *)
(* - applied: each entry a server applied, as <<index, the entry's term,   *)
(*   its command>>. A server applies an entry when its commitIndex passes  *)
(*   it.                                                                   *)
(***************************************************************************)
EXTENDS RaftServer

VARIABLES nodes, net, elected, inherited, committed, applied
vars == <<nodes, net, elected, inherited, committed, applied>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

\* Server q acknowledged the entries up to index k to leader l in term t.
Ack(l, q, t, k) ==
  [tag |-> "AppendEntriesResponse", to |-> l, from |-> q, term |-> t,
   success |-> TRUE, matchIndex |-> k]

\* The servers that acknowledged an index at or above i to leader l in term t,
\* in a message of msgs or of the sequence out.
Acknowledged(msgs, out, l, t, i) ==
  {q \in Server : \E k \in i..MaxLog :
     \/ Ack(l, q, t, k) \in msgs
     \/ \E j \in 1..Len(out) : out[j] = Ack(l, q, t, k)}

\* The leader of the server's term created the entry at index i of its log and
\* replicated it on a majority, itself included.
Replicated(new, msgs, out, i) ==
  /\ new.log[i].term = new.currentTerm
  /\ \E l \in Server : IsMajority({l} \cup Acknowledged(msgs, out, l, new.currentTerm, i))

\* What a step to the state new adds to the histories; msgs is the network
\* before it and out what it sends. Operators rather than expressions of the action, so that tla-rs
\* keeps the sets' values and not the step that computed them.
Inherits(new) ==
  {<<new.currentTerm, i, new.log[i].term, new.log[i].val>> : i \in 1..Len(new.log)}

NewlyCommitted(new, msgs, out) ==
  {<<i, new.currentTerm, new.log[i].term, new.log[i].val>> :
     i \in {j \in 1..Len(new.log) : \E k \in j..Len(new.log) : Replicated(new, msgs, out, k)}}

NewlyApplied(old, new) ==
  {<<i, new.log[i].term, new.log[i].val>> : i \in (old.commitIndex + 1)..new.commitIndex}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ elected \subseteq Term \X Server
          /\ inherited \subseteq Term \X Index \X Term \X Value
          /\ committed \subseteq Index \X Term \X Term \X Value
          /\ applied \subseteq Index \X Term \X Value

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ elected = {}
        /\ inherited = {}
        /\ committed = {}
        /\ applied = {}

\* Server p takes event e, when that changes its state or sends a message
\* not yet in net. A step that changes nothing is left out: it adds no state,
\* and every property checked here allows stuttering.
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ elected' = IF r.node.state = "Leader" /\ nodes[p].state # "Leader"
                    THEN elected \cup {<<r.node.currentTerm, p>>}
                    ELSE elected
      /\ inherited' = IF r.node.state = "Leader" /\ nodes[p].state # "Leader"
                      THEN inherited \cup Inherits(r.node)
                      ELSE inherited
      /\ committed' = committed \cup NewlyCommitted(r.node, net, r.out)
      /\ applied' = applied \cup NewlyApplied(nodes[p], r.node)

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims: Figure 3's five properties, and AppliedCommitted.           *)
(***************************************************************************)

\* Election Safety: at most one leader can be elected in a given term.
ElectionSafety == \A x, y \in elected : x[1] = y[1] => x[2] = y[2]

\* Leader Append-Only: a leader never overwrites or deletes entries in its
\* log; it only appends new entries. A step that keeps a server leader keeps
\* its term, so the log before is a prefix of the log after.
IsPrefix(a, b) == Len(a) <= Len(b) /\ \A i \in 1..Len(a) : a[i] = b[i]

LeaderAppendOnlyStep ==
  \A p \in Server : nodes[p].state = "Leader" /\ nodes'[p].state = "Leader"
                      => IsPrefix(nodes[p].log, nodes'[p].log)

LeaderAppendOnly == [][LeaderAppendOnlyStep]_vars

\* Log Matching: if two logs contain an entry with the same index and term,
\* the logs are identical in all entries up through that index.
LogMatching ==
  \A p, q \in Server : \A i \in 1..MaxLog :
    (/\ i <= Len(nodes[p].log) /\ i <= Len(nodes[q].log)
     /\ nodes[p].log[i].term = nodes[q].log[i].term)
      => \A j \in 1..i : nodes[p].log[j] = nodes[q].log[j]

\* Leader Completeness: an entry committed in a term is in the log of every
\* leader of a higher term: from its election on, whether it still leads or
\* not, and whether it was elected before the entry was committed or after.
\* Leader Append-Only keeps the entry there; the second part reads the logs of
\* the present leaders.
LeaderCompleteness ==
  \A c \in committed :
    /\ \A x \in elected : x[1] > c[2] => <<x[1], c[1], c[3], c[4]>> \in inherited
    /\ \A p \in Server :
         (nodes[p].state = "Leader" /\ nodes[p].currentTerm > c[2])
           => /\ c[1] <= Len(nodes[p].log)
              /\ nodes[p].log[c[1]] = [term |-> c[3], val |-> c[4]]

\* Not in Figure 3: a server applies only committed entries (section 5.3). It
\* ties commitIndex to committed, and fails when a leader commits an entry of
\* an earlier term by counting replicas (section 5.4.2).
AppliedCommitted ==
  \A a \in applied : \E c \in committed : c[1] = a[1] /\ c[3] = a[2] /\ c[4] = a[3]

\* State Machine Safety: no two servers apply different entries at one index.
StateMachineSafety ==
  \A c, d \in applied : c[1] = d[1] => c[2] = d[2] /\ c[3] = d[3]
=============================================================================
