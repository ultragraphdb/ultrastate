---------------------------- MODULE RaftServers -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Three of the small steps that make up a step of the cluster, and that   *)
(* each of them keeps the invariant: a server changes what is not its log, *)
(* messages are sent, and a server votes.                                  *)
(***************************************************************************)
EXTENDS RaftLogs

\* What the invariant says of the types, for use in every small step.
LEMMA HoldsTypes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap)
  PROVE  /\ L \in [Term -> Seq(Entry)] /\ ns \in [Server -> Node] /\ nt \subseteq Message
         /\ el \subseteq Term \X Server
         /\ \A q \in Server :
              /\ ns[q] \in Node /\ ns[q].me = q /\ ns[q].log \in Seq(Entry)
              /\ ns[q].currentTerm \in Term /\ ns[q].currentTerm \in Nat
              /\ Len(ns[q].log) \in Nat /\ ServerOk(L, nt, el, q, ns[q])
BY NodeTypes, TermNat DEF Holds, Types, ServersInv, ServerOk

LEMMA SameLater ==
  ASSUME NEW L \in [Term -> Seq(Entry)], NEW ns, NEW ms, NEW nt, NEW el,
         \A q \in Server : /\ ns[q].currentTerm \in Term /\ ms[q].currentTerm \in Term
                           /\ ms[q].currentTerm >= ns[q].currentTerm
  PROVE  Later(L, ns, nt, el, L, ms, nt, el)
BY DEF Later, Extends

-----------------------------------------------------------------------------
(***************************************************************************)
(* Server p goes to state n with the same log. Its term may rise; in the   *)
(* same term its vote stays, and it does not become a candidate.           *)
(***************************************************************************)
LEMMA ServerMoves ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW n \in Node, ServerOk(L, nt, el, p, n),
         n.log = ns[p].log, n.currentTerm >= ns[p].currentTerm,
         \A i \in 1..n.commitIndex : CommittedAt(com, n.log, i, n.currentTerm),
         n.currentTerm = ns[p].currentTerm =>
           /\ n.votedFor = ns[p].votedFor
           /\ n.state = "Candidate" => ns[p].state = "Candidate"
  PROVE  Holds(L, [ns EXCEPT ![p] = n], nt, el, inh, com, ap)
<1>. DEFINE ms == [ns EXCEPT ![p] = n]
            s == ns[p]
<1>0. /\ ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
      /\ \A q \in Server : /\ ms[q].log = ns[q].log /\ ms[q].currentTerm >= ns[q].currentTerm
                           /\ ms[q].currentTerm \in Nat /\ ns[q].currentTerm \in Nat
                           /\ ms[q].currentTerm \in Term /\ ns[q].currentTerm \in Term
      /\ L \in [Term -> Seq(Entry)]
  <2>1. ns \in [Server -> Node] /\ L \in [Term -> Seq(Entry)]
    BY HoldsTypes
  <2>2. ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
    BY <2>1
  <2>3. n.currentTerm \in Term /\ \A q \in Server : ns[q].currentTerm \in Term
    BY <2>1, NodeTypes
  <2>. HIDE DEF ms
  <2>. QED  BY <2>1, <2>2, <2>3, TermNat
<1>. HIDE DEF ms
<1>1. Later(L, ns, nt, el, L, ms, nt, el)
  BY <1>0, SameLater
<1>2. Types(ms, nt, el, inh, com, ap)
  BY <1>0 DEF Holds, Types
<1>3. ServersInv(L, ms, nt, el)
  BY <1>0 DEF Holds, ServersInv
<1>4. VotesInv(ms, nt, el)
  <2>1. ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, Grant(nt, q, c, t)
        PROVE  /\ ms[q].currentTerm >= t
               /\ ms[q].currentTerm = t => ms[q].votedFor = c
               /\ ms[c].currentTerm >= t
               /\ \A d \in Server : Grant(nt, q, d, t) => c = d
    BY <1>0, <2>1, TermNat DEF Holds, VotesInv
  <2>2. ASSUME NEW t \in Term, NEW l \in Server, <<t, l>> \in el
        PROVE  /\ t >= 1
               /\ ms[l].currentTerm >= t
               /\ ms[l].currentTerm = t => ms[l].votedFor = l /\ ms[l].state # "Candidate"
               /\ \E Q \in Quorum : \A q \in Q : q = l \/ Grant(nt, q, l, t)
               /\ \A c \in Server : Grant(nt, l, c, t) => c = l
    BY <1>0, <2>2, TermNat DEF Holds, VotesInv
  <2>. QED  BY <2>1, <2>2 DEF VotesInv
<1>5. RequestsInv(ms, nt)
  <2>. SUFFICES ASSUME NEW m \in nt, m.tag = "RequestVote"
                PROVE  LET c == ms[m.candidateId]
                       IN  /\ c.currentTerm >= m.term
                           /\ (c.currentTerm = m.term /\ c.state = "Candidate") =>
                                Len(c.log) = m.lastLogIndex /\ LastTerm(c.log) = m.lastLogTerm
    BY DEF RequestsInv
  <2>1. m.candidateId \in Server /\ m.term \in Nat
    BY HoldsTypes, MessageTypes, TermNat
  <2>2. LET c == ns[m.candidateId]
        IN  /\ c.currentTerm >= m.term
            /\ (c.currentTerm = m.term /\ c.state = "Candidate") =>
                 Len(c.log) = m.lastLogIndex /\ LastTerm(c.log) = m.lastLogTerm
    BY DEF Holds, RequestsInv
  <2>. QED  BY <1>0, <2>1, <2>2
<1>6. AcksInv(L, ms, nt, el)
  BY <1>0, TermNat DEF Holds, AcksInv
<1>7. KeepsInv(L, ms, nt, el)
  BY <1>0, <1>1, DeadStays DEF Holds, KeepsInv
<1>8. VotersInv(L, ms, nt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW c \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(nt, q, c, u),
                       ms[c].state = "Candidate", ms[c].currentTerm = u,
                       Accepted(L, nt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ms, nt, el, k, t) \/ Has(ms[c].log, k, t)
    BY DEF VotersInv
  <2>1. ns[c].currentTerm >= u
    BY DEF Holds, VotesInv
  <2>2. ns[c].currentTerm = u /\ ns[c].state = "Candidate"
    BY <1>0, <2>1, TermNat
  <2>3. Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)
    BY <2>2 DEF Holds, VotersInv
  <2>. QED  BY <1>0, <1>1, <2>3, DeadStays
<1>9. CompleteInv(L, ms, nt, el)
  BY <1>1, DeadStays DEF Holds, CompleteInv
<1>10. IndexInv(ms, com)
  BY <1>0 DEF Holds, IndexInv
<1>. QED  BY <1>2, <1>3, <1>4, <1>5, <1>6, <1>7, <1>8, <1>9, <1>10 DEF Holds, ms

-----------------------------------------------------------------------------
(***************************************************************************)
(* Messages are sent that report no vote and no accepted entry.            *)
(***************************************************************************)
Harmless(L, ns, el, com, m) ==
  /\ m \in Message
  /\ \A q, c, t : m # GrantMsg(q, c, t)
  /\ \A l, q, t, k : m # Ack(l, q, t, k)
  /\ m.tag = "RequestVote" =>
       LET c == ns[m.candidateId]
       IN  /\ c.currentTerm >= m.term
           /\ (c.currentTerm = m.term /\ c.state = "Candidate") =>
                Len(c.log) = m.lastLogIndex /\ LastTerm(c.log) = m.lastLogTerm
  /\ m.tag = "AppendEntries" => AppendOk(L, el, com, m)

LEMMA MessagesSent ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW O, \A m \in O : Harmless(L, ns, el, com, m)
  PROVE  Holds(L, ns, nt \cup O, el, inh, com, ap)
<1>. DEFINE mt == nt \cup O
<1>1. /\ \A q, c, t : Grant(mt, q, c, t) <=> Grant(nt, q, c, t)
      /\ \A l, q, t, k : Ack(l, q, t, k) \in mt <=> Ack(l, q, t, k) \in nt
  BY DEF Harmless, Grant
<1>2. \A m \in mt : m \in nt \/ Harmless(L, ns, el, com, m)
  OBVIOUS
<1>. HIDE DEF mt
<1>3. \A q, k, t : Accepted(L, mt, el, q, k, t) <=> Accepted(L, nt, el, q, k, t)
  BY <1>1 DEF Accepted
<1>4. \A k, t : Dead(L, ns, mt, el, k, t) <=> Dead(L, ns, nt, el, k, t)
  BY <1>3 DEF Dead
<1>5. Types(ns, mt, el, inh, com, ap)
  BY <1>2 DEF Holds, Types, Harmless
<1>6. ServersInv(L, ns, mt, el)
  BY <1>1 DEF Holds, ServersInv, ServerOk
<1>7. VotesInv(ns, mt, el)
  BY <1>1 DEF Holds, VotesInv
<1>8. RequestsInv(ns, mt)
  BY <1>2 DEF Holds, RequestsInv, Harmless
<1>9. AppendsInv(L, mt, el, com)
  BY <1>2 DEF Holds, AppendsInv, Harmless
<1>10. AcksInv(L, ns, mt, el)
  BY <1>1 DEF Holds, AcksInv
<1>11. KeepsInv(L, ns, mt, el)
  BY <1>3, <1>4 DEF Holds, KeepsInv
<1>12. VotersInv(L, ns, mt, el)
  BY <1>1, <1>3, <1>4 DEF Holds, VotersInv
<1>13. CompleteInv(L, ns, mt, el)
  BY <1>4 DEF Holds, CompleteInv
<1>14. CommitsInv(L, mt, el, com)
  BY <1>3 DEF Holds, CommitsInv, CommitOk
<1>. QED  BY <1>5, <1>6, <1>7, <1>8, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14 DEF Holds, mt

-----------------------------------------------------------------------------
(***************************************************************************)
(* Server p votes for the candidate c of a RequestVote of its own term.    *)
(***************************************************************************)
LEMMA VoteGranted ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap),
         NEW p \in Server, NEW r \in nt, r.tag = "RequestVote", r.term = ns[p].currentTerm,
         ns[p].votedFor = Nil \/ ns[p].votedFor = r.candidateId,
         UpToDate(r.lastLogTerm, r.lastLogIndex, ns[p].log)
  PROVE  Holds(L, [ns EXCEPT ![p] = [ns[p] EXCEPT !.votedFor = r.candidateId]],
               nt \cup {GrantMsg(p, r.candidateId, r.term)}, el, inh, com, ap)
<1>. DEFINE s == ns[p]
            c == r.candidateId
            v == r.term
            n == [s EXCEPT !.votedFor = c]
            ms == [ns EXCEPT ![p] = n]
            mt == nt \cup {GrantMsg(p, c, v)}
<1>0. /\ c \in Server /\ v \in Term /\ v \in Nat /\ s \in Node /\ s.currentTerm = v
      /\ L \in [Term -> Seq(Entry)] /\ ns \in [Server -> Node] /\ nt \subseteq Message
  BY HoldsTypes, MessageTypes, TermNat
<1>1. /\ n \in Node /\ n.me = s.me /\ n.currentTerm = s.currentTerm /\ n.votedFor = c
      /\ n.log = s.log /\ n.state = s.state /\ n.commitIndex = s.commitIndex
      /\ n.votesGranted = s.votesGranted /\ n.matchIndex = s.matchIndex
  BY <1>0 DEF Node, OptServer
<1>2. /\ ms \in [Server -> Node] /\ ms[p] = n /\ \A q \in Server : q # p => ms[q] = ns[q]
  BY <1>0, <1>1
<1>3. /\ \A q \in Server : /\ ms[q].currentTerm = ns[q].currentTerm /\ ms[q].log = ns[q].log
                           /\ ms[q].state = ns[q].state
                           /\ ms[q].commitIndex = ns[q].commitIndex
                           /\ ns[q].currentTerm \in Nat /\ ns[q].currentTerm \in Term
      /\ ms[p].votedFor = c /\ \A q \in Server : q # p => ms[q].votedFor = ns[q].votedFor
  BY <1>1, <1>2, HoldsTypes
<1>4. /\ GrantMsg(p, c, v) \in Message
      /\ \A q, d, t : Grant(mt, q, d, t) <=> Grant(nt, q, d, t) \/ (q = p /\ d = c /\ t = v)
      /\ \A l, q, t, k : Ack(l, q, t, k) \in mt <=> Ack(l, q, t, k) \in nt
      /\ \A m \in mt : m \in nt \/ m.tag = "RequestVoteResponse"
  BY <1>0 DEF GrantMsg, Grant, Ack, Message
\* A vote p cast before in this term was for c.
<1>5. s.votedFor \in Server => s.votedFor = c
  BY TermNat
<1>. HIDE DEF ms, n, mt
<1>6. /\ \A q, k, t : Accepted(L, mt, el, q, k, t) <=> Accepted(L, nt, el, q, k, t)
      /\ \A k, t : Dead(L, ms, mt, el, k, t) <=> Dead(L, ns, nt, el, k, t)
  <2>1. \A q, k, t : Accepted(L, mt, el, q, k, t) <=> Accepted(L, nt, el, q, k, t)
    BY <1>4 DEF Accepted
  <2>. QED  BY <1>3, <2>1 DEF Dead, Quorum
<1>7. Types(ms, mt, el, inh, com, ap)
  BY <1>0, <1>2, <1>4 DEF Holds, Types, mt
<1>8. ServersInv(L, ms, mt, el)
  <2>1. ASSUME NEW q \in Server PROVE ServerOk(L, mt, el, q, ns[q])
    BY <1>4 DEF Holds, ServersInv, ServerOk
  <2>2. ServerOk(L, mt, el, p, n)
    BY <1>0, <1>1, <1>5, <2>1 DEF ServerOk
  <2>. QED  BY <1>2, <2>1, <2>2 DEF ServersInv
<1>9. VotesInv(ms, mt, el)
  <2>1. /\ ns[c].currentTerm >= v
        /\ \A d \in Server : Grant(nt, p, d, v) => d = c
        /\ <<v, p>> \in el => p = c
    BY <1>0, <1>5 DEF Holds, RequestsInv, VotesInv
  <2>2. ASSUME NEW q \in Server, NEW d \in Server, NEW t \in Term, Grant(mt, q, d, t)
        PROVE  /\ ms[q].currentTerm >= t
               /\ ms[q].currentTerm = t => ms[q].votedFor = d
               /\ ms[d].currentTerm >= t
               /\ \A x \in Server : Grant(mt, q, x, t) => d = x
    <3>1. CASE Grant(nt, q, d, t)
      <4>1. /\ ns[q].currentTerm >= t
            /\ ns[q].currentTerm = t => ns[q].votedFor = d
            /\ ns[d].currentTerm >= t /\ \A x \in Server : Grant(nt, q, x, t) => d = x
        BY <3>1 DEF Holds, VotesInv
      <4>2. ms[q].currentTerm = t => ms[q].votedFor = d
        <5>1. CASE q = p
          BY <1>0, <1>3, <1>5, <4>1, <5>1
        <5>2. CASE q # p
          BY <1>3, <4>1, <5>2
        <5>. QED  BY <5>1, <5>2
      <4>3. ASSUME NEW x \in Server, Grant(mt, q, x, t) PROVE d = x
        <5>1. CASE Grant(nt, q, x, t)
          BY <4>1, <5>1
        <5>2. CASE q = p /\ x = c /\ t = v
          BY <2>1, <3>1, <5>2
        <5>. QED  BY <1>4, <4>3, <5>1, <5>2
      <4>. QED  BY <1>3, <4>1, <4>2, <4>3
    <3>2. CASE q = p /\ d = c /\ t = v
      BY <1>0, <1>3, <1>4, <2>1, <3>2
    <3>. QED  BY <1>4, <2>2, <3>1, <3>2
  <2>3. ASSUME NEW t \in Term, NEW l \in Server, <<t, l>> \in el
        PROVE  /\ t >= 1
               /\ ms[l].currentTerm >= t
               /\ ms[l].currentTerm = t => ms[l].votedFor = l /\ ms[l].state # "Candidate"
               /\ \E Q \in Quorum : \A q \in Q : q = l \/ Grant(mt, q, l, t)
               /\ \A d \in Server : Grant(mt, l, d, t) => d = l
    <3>1. /\ t >= 1
          /\ ns[l].currentTerm >= t
          /\ ns[l].currentTerm = t => ns[l].votedFor = l /\ ns[l].state # "Candidate"
          /\ \E Q \in Quorum : \A q \in Q : q = l \/ Grant(nt, q, l, t)
          /\ \A d \in Server : Grant(nt, l, d, t) => d = l
      BY <2>3 DEF Holds, VotesInv
    <3>. QED  BY <1>0, <1>3, <1>4, <1>5, <2>1, <2>3, <3>1
  <2>. QED  BY <2>2, <2>3 DEF VotesInv
<1>10. RequestsInv(ms, mt)
  BY <1>0, <1>3, <1>4, MessageTypes DEF Holds, RequestsInv
<1>11. AppendsInv(L, mt, el, com)
  BY <1>4 DEF Holds, AppendsInv
<1>12. AcksInv(L, ms, mt, el)
  BY <1>3, <1>4 DEF Holds, AcksInv
<1>13. KeepsInv(L, ms, mt, el)
  BY <1>3, <1>6 DEF Holds, KeepsInv
<1>14. VotersInv(L, ms, mt, el)
  <2>. SUFFICES ASSUME NEW q \in Server, NEW d \in Server, NEW t \in Term, NEW u \in Term,
                       NEW k \in 1..MaxLog, t < u, Grant(mt, q, d, u),
                       ms[d].state = "Candidate", ms[d].currentTerm = u,
                       Accepted(L, mt, el, q, k, t), Has(L[t], k, t)
                PROVE  Dead(L, ms, mt, el, k, t) \/ Has(ms[d].log, k, t)
    BY DEF VotersInv
  <2>1. CASE Grant(nt, q, d, u)
    BY <1>3, <1>6, <2>1 DEF Holds, VotersInv
  <2>2. CASE q = p /\ d = c /\ u = v
    <3>1. Dead(L, ns, nt, el, k, t) \/ Has(s.log, k, t)
      BY <1>6, <2>2 DEF Holds, KeepsInv
    <3>2. Len(ns[c].log) = r.lastLogIndex /\ LastTerm(ns[c].log) = r.lastLogTerm
      BY <1>3, <2>2 DEF Holds, RequestsInv
    <3>3. ASSUME Has(s.log, k, t) PROVE Dead(L, ns, nt, el, k, t) \/ Has(ns[c].log, k, t)
      <4>1. /\ s.log \in Seq(Entry) /\ ns[c].log \in Seq(Entry)
            /\ LogOk(L, s.log) /\ LogOk(L, ns[c].log)
        BY <1>0, HoldsTypes DEF ServerOk
      <4>. QED  BY <1>0, <3>2, <3>3, <4>1, UpToDateHas DEF Holds
    <3>. QED  BY <1>3, <1>6, <2>2, <3>1, <3>3
  <2>. QED  BY <1>4, <2>1, <2>2
<1>15. CompleteInv(L, ms, mt, el)
  BY <1>6 DEF Holds, CompleteInv
<1>16. CommitsInv(L, mt, el, com)
  BY <1>6 DEF Holds, CommitsInv, CommitOk
<1>17. IndexInv(ms, com)
  BY <1>3 DEF Holds, IndexInv
<1>. QED  BY <1>7, <1>8, <1>9, <1>10, <1>11, <1>12, <1>13, <1>14, <1>15, <1>16, <1>17
          DEF Holds, ms, n, mt
=============================================================================
