--------------------------- MODULE RaftInvariant ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of RaftCluster. It speaks of a table L that the *)
(* specification does not keep: L[t] is the log of the leader of term t,   *)
(* as long as it ever was, and empty if term t has no leader. The          *)
(* invariant says that such a table exists.                                *)
(*                                                                         *)
(* Every operator takes the state as arguments: ns the servers, nt the     *)
(* network, el, inh, com and ap the histories elected, inherited,          *)
(* committed and applied. So a step of the cluster can be proved as a      *)
(* chain of smaller ones, whose states between are no states of the        *)
(* cluster.                                                                *)
(***************************************************************************)
EXTENDS RaftCluster

\* What the proofs assume of the constants.
ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxTerm \in Nat
                    /\ MaxLog \in Nat
                    /\ MaxValue \in Nat
                    /\ Buggy = FALSE

Quorum == {Q \in SUBSET Server : IsMajority(Q)}

\* Server q voted for c in term t, as its response says.
GrantMsg(q, c, t) ==
  [tag |-> "RequestVoteResponse", to |-> c, from |-> q, term |-> t, voteGranted |-> TRUE]
Grant(nt, q, c, t) == GrantMsg(q, c, t) \in nt

\* Log a holds an entry of term t at index k.
Has(a, k, t) == k <= Len(a) /\ a[k].term = t

\* An entry of term t in log a came from the leader of t, with all before it.
LogOk(L, a) ==
  \A i \in 1..Len(a) :
    /\ i <= Len(L[a[i].term])
    /\ \A j \in 1..i : a[j] = L[a[i].term][j]

\* Server q holds the leader of t's log up to index k, or did: it is that
\* leader, or acknowledged k to it.
Accepted(L, nt, el, q, k, t) ==
  \/ <<t, q>> \in el /\ k <= Len(L[t])
  \/ \E l \in Server, j \in k..MaxLog : Ack(l, q, t, j) \in nt

\* No majority can ever accept index k of term t any more.
Dead(L, ns, nt, el, k, t) ==
  \E Q \in Quorum : \A q \in Q : ns[q].currentTerm > t /\ ~ Accepted(L, nt, el, q, k, t)

\* Index i of log a was committed in a term up to t.
CommittedAt(com, a, i, t) ==
  /\ i <= Len(a)
  /\ \E u \in Term : u <= t /\ <<i, u, a[i].term, a[i].val>> \in com

-----------------------------------------------------------------------------
Types(ns, nt, el, inh, com, ap) ==
  /\ ns \in [Server -> Node]
  /\ nt \subseteq Message
  /\ el \subseteq Term \X Server
  /\ inh \subseteq Term \X Index \X Term \X Value
  /\ com \subseteq Index \X Term \X Term \X Value
  /\ ap \subseteq Index \X Term \X Value

\* The leaders' logs.
LeadersInv(L, el) ==
  \A t \in Term :
    /\ LogOk(L, L[t])
    /\ \A i \in 1..Len(L[t]) : L[t][i].term <= t
    /\ L[t] # <<>> => \E x \in Server : <<t, x>> \in el

\* A server.
ServerOk(L, nt, el, p, s) ==
  /\ s.me = p
  /\ LogOk(L, s.log)
  /\ \A i \in 1..Len(s.log) : s.log[i].term <= s.currentTerm
  /\ s.state # "Follower" => s.votedFor = p /\ s.currentTerm >= 1
  /\ s.state = "Candidate" =>
       \A q \in s.votesGranted : q = p \/ Grant(nt, q, p, s.currentTerm)
  /\ s.state = "Leader" =>
       /\ <<s.currentTerm, p>> \in el
       /\ s.log = L[s.currentTerm]
       /\ \A q \in Server : s.matchIndex[q] >= 1 =>
            Ack(p, q, s.currentTerm, s.matchIndex[q]) \in nt

ServersInv(L, ns, nt, el) == \A p \in Server : ServerOk(L, nt, el, p, ns[p])

\* A server votes once in a term, and a leader got the votes of a majority.
VotesInv(ns, nt, el) ==
  /\ \A q, c \in Server, t \in Term : Grant(nt, q, c, t) =>
       /\ ns[q].currentTerm >= t
       /\ ns[q].currentTerm = t => ns[q].votedFor = c
       /\ ns[c].currentTerm >= t
       /\ \A d \in Server : Grant(nt, q, d, t) => c = d
  /\ \A t \in Term, l \in Server : <<t, l>> \in el =>
       /\ t >= 1
       /\ ns[l].currentTerm >= t
       /\ ns[l].currentTerm = t => ns[l].votedFor = l /\ ns[l].state # "Candidate"
       /\ \E Q \in Quorum : \A q \in Q : q = l \/ Grant(nt, q, l, t)
       /\ \A c \in Server : Grant(nt, l, c, t) => c = l

\* A RequestVote describes the log its candidate still has.
RequestsInv(ns, nt) ==
  \A m \in nt : m.tag = "RequestVote" =>
    LET c == ns[m.candidateId]
    IN  /\ c.currentTerm >= m.term
        /\ (c.currentTerm = m.term /\ c.state = "Candidate") =>
             Len(c.log) = m.lastLogIndex /\ LastTerm(c.log) = m.lastLogTerm

\* An AppendEntries quotes its leader's log.
AppendOk(L, el, com, m) ==
  /\ <<m.term, m.leaderId>> \in el
  /\ \/ m.prevLogIndex = 0
     \/ m.prevLogTerm = 0
     \/ Has(L[m.term], m.prevLogIndex, m.prevLogTerm)
  /\ m.entries # <<>> =>
       /\ m.prevLogIndex + 1 <= Len(L[m.term])
       /\ m.entries[1] = L[m.term][m.prevLogIndex + 1]
  /\ \A i \in 1..m.leaderCommit : CommittedAt(com, L[m.term], i, m.term)

AppendsInv(L, nt, el, com) ==
  \A m \in nt : m.tag = "AppendEntries" => AppendOk(L, el, com, m)

AcksInv(L, ns, nt, el) ==
  \A l, q \in Server, t \in Term, k \in Index : Ack(l, q, t, k) \in nt =>
    <<t, l>> \in el /\ ns[q].currentTerm >= t /\ k <= Len(L[t])

-----------------------------------------------------------------------------
(***************************************************************************)
(* What becomes of an entry of term t at index k of its leader's log. As   *)
(* long as a majority may still accept it, so that it may be committed:    *)
(* who accepted it still has it, whoever such a server votes for has it,   *)
(* and so has the leader of every later term.                              *)
(***************************************************************************)
KeepsInv(L, ns, nt, el) ==
  \A q \in Server, t \in Term, k \in 1..MaxLog :
    (Accepted(L, nt, el, q, k, t) /\ Has(L[t], k, t))
      => Dead(L, ns, nt, el, k, t) \/ Has(ns[q].log, k, t)

VotersInv(L, ns, nt, el) ==
  \A q, c \in Server, t, u \in Term, k \in 1..MaxLog :
    (/\ t < u /\ Grant(nt, q, c, u)
     /\ ns[c].state = "Candidate" /\ ns[c].currentTerm = u
     /\ Accepted(L, nt, el, q, k, t) /\ Has(L[t], k, t))
      => Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)

CompleteInv(L, ns, nt, el) ==
  \A u \in Term, x \in Server : <<u, x>> \in el =>
    \A t \in Term, k \in 1..MaxLog : t < u =>
      \/ Dead(L, ns, nt, el, k, t)
      \/ k <= Len(L[t]) /\ (Has(L[t], k, t) => Has(L[u], k, t))

\* A committed entry lies at or below one of its leader's own term that a
\* majority accepted.
CommitOk(L, nt, el, c) ==
  /\ c[1] >= 1
  /\ \E k \in c[1]..MaxLog :
       /\ Has(L[c[2]], k, c[2])
       /\ L[c[2]][c[1]] = [term |-> c[3], val |-> c[4]]
       /\ \E Q \in Quorum : \A q \in Q : Accepted(L, nt, el, q, k, c[2])

CommitsInv(L, nt, el, com) == \A c \in com : CommitOk(L, nt, el, c)

\* Up to commitIndex, a log holds committed entries.
IndexInv(ns, com) ==
  \A p \in Server : \A i \in 1..ns[p].commitIndex :
    CommittedAt(com, ns[p].log, i, ns[p].currentTerm)

\* The entries of earlier terms in a leader's log were there at its election.
InheritedInv(L, el, inh) ==
  \A u \in Term, x \in Server : <<u, x>> \in el =>
    \A j \in 1..Len(L[u]) : L[u][j].term < u => <<u, j, L[u][j].term, L[u][j].val>> \in inh

AppliedInv(com, ap) ==
  \A a \in ap : \E c \in com : c[1] = a[1] /\ c[3] = a[2] /\ c[4] = a[3]

Holds(L, ns, nt, el, inh, com, ap) ==
  /\ L \in [Term -> Seq(Entry)]
  /\ Types(ns, nt, el, inh, com, ap)
  /\ LeadersInv(L, el)
  /\ ServersInv(L, ns, nt, el)
  /\ VotesInv(ns, nt, el)
  /\ RequestsInv(ns, nt)
  /\ AppendsInv(L, nt, el, com)
  /\ AcksInv(L, ns, nt, el)
  /\ KeepsInv(L, ns, nt, el)
  /\ VotersInv(L, ns, nt, el)
  /\ CompleteInv(L, ns, nt, el)
  /\ CommitsInv(L, nt, el, com)
  /\ IndexInv(ns, com)
  /\ InheritedInv(L, el, inh)
  /\ AppliedInv(com, ap)

RaftInv == \E L \in [Term -> Seq(Entry)] :
             Holds(L, nodes, net, elected, inherited, committed, applied)
=============================================================================
