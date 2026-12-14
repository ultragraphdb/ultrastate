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
(* Three history variables hold what Figure 3 speaks of and a server does  *)
(* not keep: elected, each <<term, server>> that became leader; committed, *)
(* each entry a leader committed, as <<index, the leader's term, the       *)
(* entry's term, its command>>; applied, each entry a server applied, as   *)
(* <<index, the entry's term, its command>>. A server applies an entry     *)
(* when it commits it.                                                     *)
(***************************************************************************)
EXTENDS RaftServer

VARIABLES nodes, net, elected, committed, applied
vars == <<nodes, net, elected, committed, applied>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

\* The entries a server commits in a step from old to new, with their index:
\* with its term, and without. Operators rather than expressions of the
\* action, so that tla-rs keeps the sets' values and not the step that
\* computed them.
NewlyCommitted(old, new) ==
  {<<i, new.currentTerm, new.log[i].term, new.log[i].val>> :
     i \in (old.commitIndex + 1)..new.commitIndex}

NewlyApplied(old, new) ==
  {<<i, new.log[i].term, new.log[i].val>> : i \in (old.commitIndex + 1)..new.commitIndex}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ elected \subseteq Term \X Server
          /\ committed \subseteq Index \X Term \X Term \X Value
          /\ applied \subseteq Index \X Term \X Value

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ elected = {}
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
      /\ committed' = IF r.node.state = "Leader"
                      THEN committed \cup NewlyCommitted(nodes[p], r.node)
                      ELSE committed
      /\ applied' = applied \cup NewlyApplied(nodes[p], r.node)

Next == \E p \in Server :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(***************************************************************************)
(* The claims: Figure 3's five properties.                                 *)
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
\* leader of a higher term. A leader commits an entry (section 5.3); a
\* follower that learns of it applies it.
LeaderCompleteness ==
  \A c \in committed : \A p \in Server :
    (nodes[p].state = "Leader" /\ nodes[p].currentTerm > c[2])
      => /\ c[1] <= Len(nodes[p].log)
         /\ nodes[p].log[c[1]] = [term |-> c[3], val |-> c[4]]

\* State Machine Safety: no two servers apply different entries at one index.
StateMachineSafety ==
  \A c, d \in applied : c[1] = d[1] => c[2] = d[2] /\ c[3] = d[3]
=============================================================================
