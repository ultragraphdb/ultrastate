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
(* not keep:                                                               *)
(* - elected: each <<term, server>> that became leader;                    *)
(* - leaderLog: each entry that the log of a term's leader held while it   *)
(*   led, as <<the leader's term, index, the entry's term, its command>>.  *)
(*   A leader only appends, so these are the entries of one log for each   *)
(*   term. Those of earlier terms were there at its election;              *)
(* - applied: each entry a server applied, as <<index, the entry's term,   *)
(*   its command>>. A server applies an entry when its commitIndex passes  *)
(*   it.                                                                   *)
(*                                                                         *)
(* No history is computed from net. Which entries are committed follows    *)
(* from leaderLog and the acknowledgements in net: an entry is committed   *)
(* once the leader of its term has replicated it on a majority, and with   *)
(* it every entry before it (section 5.3), whether or not that leader      *)
(* learns of it.                                                           *)
(***************************************************************************)
EXTENDS RaftServer

VARIABLES nodes, net, elected, leaderLog, applied
vars == <<nodes, net, elected, leaderLog, applied>>

Range(sq) == {sq[i] : i \in DOMAIN sq}

\* Server q acknowledged the entries up to index k to leader l in term t.
Ack(l, q, t, k) ==
  [tag |-> "AppendEntriesResponse", to |-> l, from |-> q, term |-> t,
   success |-> TRUE, matchIndex |-> k]

\* The log of the server state s as entries of leaderLog. An operator rather than an expression of
\* the action, as NewlyApplied is, so that tla-rs keeps the sets' values and not the step that
\* computed them.
LogOf(s) == {<<s.currentTerm, i, s.log[i].term, s.log[i].val>> : i \in 1..Len(s.log)}

\* The leader of term t created the entry at index k of its log and replicated it on a majority,
\* itself included. logs is leaderLog and msgs the network: the generator translates an operator
\* that takes them as parameters, not one that reads the variables.
Replicated(logs, msgs, t, k) ==
  /\ \E v \in Value : <<t, k, t, v>> \in logs
  /\ \E l \in Server :
       IsMajority({l} \cup {q \in Server : \E j \in k..MaxLog : Ack(l, q, t, j) \in msgs})

\* The entry at index i of the log of term t's leader is committed in term t, by itself or by one
\* after it.
IsCommitted(logs, msgs, t, i) == \E k \in i..MaxLog : Replicated(logs, msgs, t, k)

\* The entries a step from the state old to the state new applies.
NewlyApplied(old, new) ==
  {<<i, new.log[i].term, new.log[i].val>> : i \in (old.commitIndex + 1)..new.commitIndex}

TypeOK == /\ nodes \in [Server -> Node]
          /\ net \subseteq Message
          /\ elected \subseteq Term \X Server
          /\ leaderLog \subseteq Term \X Index \X Term \X Value
          /\ applied \subseteq Index \X Term \X Value

Init == /\ nodes = [p \in Server |-> InitNode(p)]
        /\ net = {}
        /\ elected = {}
        /\ leaderLog = {}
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
      /\ leaderLog' = IF r.node.state = "Leader"
                      THEN leaderLog \cup LogOf(r.node)
                      ELSE leaderLog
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
  \A c \in leaderLog : IsCommitted(leaderLog, net, c[1], c[2]) =>
    /\ \A x \in elected : x[1] > c[1] => <<x[1], c[2], c[3], c[4]>> \in leaderLog
    /\ \A p \in Server :
         (nodes[p].state = "Leader" /\ nodes[p].currentTerm > c[1])
           => /\ c[2] <= Len(nodes[p].log)
              /\ nodes[p].log[c[2]] = [term |-> c[3], val |-> c[4]]

\* Not in Figure 3: a server applies only committed entries (section 5.3). It
\* ties commitIndex to IsCommitted, and fails when a leader commits an entry of
\* an earlier term by counting replicas (section 5.4.2).
AppliedCommitted ==
  \A a \in applied : \E c \in leaderLog :
    c[2] = a[1] /\ c[3] = a[2] /\ c[4] = a[3] /\ IsCommitted(leaderLog, net, c[1], c[2])

\* State Machine Safety: no two servers apply different entries at one index.
StateMachineSafety ==
  \A c, d \in applied : c[1] = d[1] => c[2] = d[2] /\ c[3] = d[3]
=============================================================================
