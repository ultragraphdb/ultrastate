------------------------- MODULE ParliamentMessages -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Each step keeps what the invariant says of messages, votes and written  *)
(* decrees.                                                                *)
(***************************************************************************)
EXTENDS ParliamentLedger

\* A message that only one event sends was sent by that event.
LEMMA Sends ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), NEW m \in O
  PROVE  /\ m.tag = "NextBallot" => Tries(nodes[p], e, n, O)
         /\ m.tag = "LastVote" => Promises(nodes[p], e, n, O)
         /\ m.tag = "BeginBallot" => Proposes(nodes[p], e, n, O)
         /\ m.tag = "Voted" => Casts(nodes[p], e, n, O)
         /\ m.tag = "Success" => Counts(nodes[p], e, n, O)
BY TakesGrow DEF Acts, Tries, Promises, Collects, Proposes, Casts, Counts, Learns, Forgets

LEMMA OwnBallot ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O), nodes[p].status # "idle"
  PROVE  nodes[p].lastTried \in Ballot /\ Owner(nodes[p].lastTried) = p
BY TakesGrow, SlipNow, NodeTypes, BallotInt DEF Held, Takes, ParliamentInv, LedgerInv

LEMMA PrefixKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  PrefixInv'
<1>1. SUFFICES ASSUME NEW m \in net', m.tag = "NextBallot", NEW k \in Number, k <= m.n
               PROVE  nodes'[Owner(m.b)].outcome[k] # NoDecree
  BY DEF PrefixInv
<1>2. m \in Message /\ Owner(m.b) \in Legislator
  BY <1>1, TakesGrow, MessageTypes, BallotInt, OwnerType
<1>3. nodes[Owner(m.b)].outcome[k] # NoDecree
  <2>1. CASE m \in net
    BY <1>1, <2>1 DEF Takes, ParliamentInv, PrefixInv
  <2>2. CASE m \in O
    <3>1. Tries(nodes[p], e, n, O)
      BY <1>1, <2>2, Sends
    <3>2. m.n = Prefix(nodes[p]) /\ Owner(m.b) = p
      BY <2>2, <3>1 DEF Tries, Takes, ParliamentInv, LedgerInv
    <3>. QED  BY <1>1, <3>2, TakesGrow, PrefixIs
  <2>. QED  BY <2>1, <2>2, TakesGrow
<1>. QED  BY <1>2, <1>3, TakesGrow DEF Grows

LEMMA ReportKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  ReportInv'
<1>. DEFINE s == nodes[p]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator
      /\ Grows /\ TypeOK /\ TypeOK'
  BY TakesGrow
<1>1. SUFFICES ASSUME NEW m \in net', m.tag = "LastVote"
               PROVE  /\ nodes'[m.pst].nextBal >= m.b
                      /\ \A k \in Number :
                           \/ m.known[k] # NoDecree
                           \/ nodes'[Owner(m.b)].outcome[k] # NoDecree
                           \/ /\ PromiseNext(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec)
                              /\ m.vote[k].bal = NoBallot => m.vote[k].dec = NoDecree
  BY NextTerms DEF ReportInv
<1>2. /\ m \in Message /\ Owner(m.b) \in Legislator /\ m.b \in Ballot /\ m.b \in Nat
      /\ m.pst \in Legislator
  BY <1>1, TakesGrow, MessageTypes, BallotInt, OwnerType
<1>3. CASE m \in net
  <2>1. /\ nodes[m.pst].nextBal >= m.b
        /\ \A k \in Number :
             \/ m.known[k] # NoDecree
             \/ nodes[Owner(m.b)].outcome[k] # NoDecree
             \/ /\ Promise(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec)
                /\ m.vote[k].bal = NoBallot => m.vote[k].dec = NoDecree
    BY <1>1, <1>3 DEF Takes, ParliamentInv, ReportInv
  <2>2. nodes'[m.pst].nextBal >= m.b
    BY <1>0, <1>2, <2>1, NextBalStays
  <2>3. \A k \in Number : nodes[Owner(m.b)].outcome[k] # NoDecree =>
                            nodes'[Owner(m.b)].outcome[k] # NoDecree
    BY <1>0, <1>2 DEF Grows
  <2>4. \A k \in Number : Promise(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec) =>
                            PromiseNext(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec)
    BY <1>0, <1>2, PromiseStays
  <2>. QED  BY <2>1, <2>2, <2>3, <2>4
<1>4. CASE m \in O
  <2>1. Promises(s, e, n, O)
    BY <1>1, <1>4, Sends
  <2>2. /\ e.tag = "NextBallot" /\ m.b = e.b /\ m.pst = s.me /\ s.me = p /\ e.n \in OptNumber
        /\ e.b > s.nextBal /\ n.nextBal = e.b /\ e \in net /\ votes' = votes
    BY <1>4, <2>1, FromNet, TakesGrow DEF Promises, Takes, ParliamentInv, LedgerInv
  <2>3. ASSUME NEW k \in Number, m.known[k] = NoDecree,
               nodes'[Owner(m.b)].outcome[k] = NoDecree
        PROVE  /\ PromiseNext(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec)
               /\ m.vote[k].bal = NoBallot => m.vote[k].dec = NoDecree
    <3>1. ~ (k <= e.n)
      <4>1. nodes[Owner(m.b)].outcome[k] = NoDecree
        BY <1>0, <1>2, <2>3 DEF Grows
      <4>. QED  BY <2>2, <4>1 DEF Takes, ParliamentInv, PrefixInv
    <3>2. s.outcome[k] = NoDecree
      BY <1>4, <2>1, <2>3, <3>1 DEF Promises
    <3>3. m.vote[k].bal = s.prevBal[k] /\ m.vote[k].dec = s.prevDec[k]
      BY <1>4, <2>1, <2>2, <3>1, <3>2, NumberInt DEF Promises
    <3>4. /\ s.prevBal[k] <= s.nextBal
          /\ s.prevBal[k] # NoBallot => <<s.prevBal[k], s.prevDec[k]>> \in votes[p][k]
          /\ \A vt \in votes[p][k] : vt[1] <= s.prevBal[k]
          /\ s.prevBal[k] = NoBallot => s.prevDec[k] = NoDecree
      BY <1>0 DEF Takes, ParliamentInv, LedgerInv
    <3>5. s.prevBal[k] < m.b
      BY <1>0, <1>2, <2>2, <3>4, BalsInt
    <3>. QED  BY <1>0, <1>2, <2>2, <3>3, <3>4, <3>5 DEF PromiseNext
  <2>. QED  BY <1>0, <1>2, <2>2, <2>3
<1>. QED  BY <1>1, <1>3, <1>4, TakesGrow

-----------------------------------------------------------------------------
(***************************************************************************)
(* A president proposes one decree for a number in a ballot.               *)
(***************************************************************************)
Polled(m, x) ==
  /\ x.lastTried >= m.b
  /\ x.lastTried = m.b => /\ x.status # "trying"
                          /\ x.status = "polling" => x.decree[m.num] = m.d

LEMMA BeginKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  BeginInv'
<1>. DEFINE s == nodes[p]
            Is(m) == m.tag = "BeginBallot"
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator
      /\ Grows /\ TypeOK /\ TypeOK' /\ net' = net \cup O /\ Acts(s, e, n, O)
      /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q]
  BY TakesGrow
<1>1. \A m \in net' : Is(m) => /\ m \in Message /\ m.b \in Ballot /\ m.b \in Nat /\ m.num \in Number
                               /\ m.d \in Decree /\ Owner(m.b) \in Legislator
  BY TakesGrow, MessageTypes, BallotInt, OwnerType
<1>2. \A m \in net : Is(m) =>
        /\ Safe(m.num, m.b, m.d) /\ Polled(m, nodes[Owner(m.b)])
        /\ \A x \in net : Is(x) /\ x.b = m.b /\ x.num = m.num => x.d = m.d
  BY DEF Takes, ParliamentInv, BeginInv, Polled
<1>3. \A m \in O : Is(m) =>
        /\ Proposes(s, e, n, O) /\ m.b = s.lastTried /\ m.num = e.num /\ m.d = n.decree[e.num]
        /\ Owner(m.b) = p /\ s.status = "polling" /\ s.decree[e.num] = NoDecree
        /\ n.status = "polling" /\ n.lastTried = s.lastTried
  BY Sends, OwnBallot DEF Proposes
<1>4. ASSUME NEW m \in net', Is(m) PROVE SafeNext(m.num, m.b, m.d)
  <2>1. CASE m \in net
    BY <1>0, <1>1, <1>2, <1>4, <2>1, SafeStays
  <2>2. CASE m \in O
    BY <1>0, <1>1, <1>3, <1>4, <2>2, ProposeKeeps, DecreeNo DEF PollsNext
  <2>. QED  BY <1>0, <2>1, <2>2
<1>5. ASSUME NEW m \in net', Is(m) PROVE Polled(m, nodes'[Owner(m.b)])
  <2>1. CASE m \in O
    <3>1. s.lastTried \in Int
      BY <1>0, BalsInt
    <3>. QED  BY <1>0, <1>3, <1>5, <2>1, <3>1 DEF Polled
  <2>2. CASE m \in net /\ Owner(m.b) # p
    BY <1>0, <1>1, <1>2, <1>5, <2>2
  <2>3. CASE m \in net /\ Owner(m.b) = p
    <3>1. Polled(m, s) /\ s.lastTried \in Int /\ n.lastTried \in Int /\ m.b \in Nat
      BY <1>0, <1>1, <1>2, <1>5, <2>3, BalsInt, BalsIntNext
    <3>2. CASE Tries(s, e, n, O)
      <4>1. n.lastTried > s.lastTried
        BY <3>2 DEF Tries
      <4>. QED  BY <1>0, <2>3, <3>1, <4>1 DEF Polled
    <3>3. CASE Collects(s, e, n, O)
      BY <1>0, <2>3, <3>1, <3>3 DEF Collects, Polled
    <3>4. CASE Proposes(s, e, n, O)
      <4>1. s.lastTried = m.b => m.num # e.num
        BY <1>1, <1>5, <3>1, <3>4, DecreeNo DEF Proposes, Polled
      <4>. QED  BY <1>0, <1>1, <1>5, <2>3, <3>1, <3>4, <4>1 DEF Proposes, Polled
    <3>5. CASE Forgets(s, e, n, O)
      BY <1>0, <2>3, <3>1, <3>5 DEF Forgets, Polled
    <3>6. CASE Promises(s, e, n, O) \/ Casts(s, e, n, O) \/ Counts(s, e, n, O) \/ Learns(s, e, n, O)
      <4>1. n.lastTried = s.lastTried /\ n.status = s.status /\ n.decree = s.decree
        BY <3>6 DEF Promises, Casts, Counts, Learns, SameSlip
      <4>. QED  BY <1>0, <2>3, <3>1, <4>1 DEF Polled
    <3>. QED  BY <1>0, <3>2, <3>3, <3>4, <3>5, <3>6 DEF Acts
  <2>. QED  BY <1>0, <2>1, <2>2, <2>3
<1>6. ASSUME NEW m \in net', Is(m), NEW x \in net', Is(x), x.b = m.b, x.num = m.num
      PROVE  x.d = m.d
  <2>1. ASSUME NEW y \in net, Is(y), NEW z \in O, Is(z), y.b = z.b, y.num = z.num PROVE FALSE
    <3>1. s.decree[e.num] = y.d
      BY <1>2, <1>3, <2>1 DEF Polled
    <3>. QED  BY <1>0, <1>1, <1>3, <2>1, <3>1, DecreeNo
  <2>2. CASE m \in net /\ x \in net
    BY <1>2, <1>6, <2>2
  <2>3. CASE m \in O /\ x \in O
    BY <1>3, <1>6, <2>3
  <2>. QED  BY <1>0, <1>6, <2>1, <2>2, <2>3
<1>7. \A m \in net' : Is(m) => Safe(m.num, m.b, m.d)'
  BY <1>4, SafePrimed
<1>. QED  BY <1>5, <1>6, <1>7 DEF BeginInv, Polled

LEMMA VotedKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  VotedInv'
<1>0. /\ p \in Legislator /\ Grows /\ TypeOK /\ TypeOK' /\ net' = net \cup O /\ O \subseteq Message
      /\ net \subseteq Message /\ Acts(nodes[p], e, n, O)
      /\ \A q \in Legislator : q # p => votes'[q] = votes[q]
  BY TakesGrow
<1>1. VotedInv
  BY DEF Takes, ParliamentInv
<1>2. ASSUME NEW m \in net', m.tag = "Voted"
      PROVE  \E d \in Decree : <<m.b, d>> \in votes'[m.pst][m.num]
  <2>1. CASE m \in net
    BY <1>0, <1>1, <1>2, <2>1, MessageTypes DEF VotedInv, Grows
  <2>2. CASE m \in O
    <3>1. Casts(nodes[p], e, n, O)
      BY <1>2, <2>2, Sends
    <3>2. m.b = e.b /\ m.num = e.num /\ m.pst = p /\ e.d \in Decree /\ e.tag = "BeginBallot"
      BY <2>2, <3>1 DEF Casts, Takes, ParliamentInv, LedgerInv
    <3>. QED  BY <3>2 DEF Takes, Moves
  <2>. QED  BY <1>0, <2>1, <2>2
<1>3. ASSUME NEW q \in Legislator, NEW k \in Number, NEW vt \in votes'[q][k]
      PROVE  \E m \in net' : m.tag = "BeginBallot" /\ m.num = k /\ m.b = vt[1] /\ m.d = vt[2]
  <2>1. CASE vt \in votes[q][k]
    BY <1>0, <1>1, <2>1 DEF VotedInv
  <2>2. CASE vt \notin votes[q][k]
    <3>1. q = p /\ e.tag = "BeginBallot"
      BY <1>0, <1>3, <2>2, TakesGrow
    <3>2. k = e.num /\ vt = <<e.b, e.d>>
      BY <1>3, <2>2, <3>1 DEF Takes, Moves
    <3>. QED  BY <1>0, <3>1, <3>2, FromNet
  <2>. QED  BY <2>1, <2>2
<1>. QED  BY <1>2, <1>3 DEF VotedInv

LEMMA OutcomeKept ==
  ASSUME NEW p, NEW e, NEW n, NEW O, Takes(p, e, n, O)
  PROVE  OutcomeInv'
<1>. DEFINE s == nodes[p]
<1>0. /\ s \in Node /\ n \in Node /\ nodes'[p] = n /\ p \in Legislator
      /\ Grows /\ TypeOK /\ TypeOK' /\ net' = net \cup O /\ Acts(s, e, n, O)
      /\ net \subseteq Message /\ O \subseteq Message
      /\ \A q \in Legislator : q # p => nodes'[q] = nodes[q]
      /\ \A k \in Number : Chosen(k) \subseteq ChosenNext(k)
  BY TakesGrow, ChosenStays
<1>1. /\ \A q \in Legislator, k \in Number :
           nodes[q].outcome[k] # NoDecree => nodes[q].outcome[k] \in Chosen(k)
      /\ \A m \in net : m.tag = "Success" => m.d \in Chosen(m.num)
      /\ \A m \in net : m.tag = "LastVote" =>
           \A k \in Number : m.known[k] # NoDecree => m.known[k] \in Chosen(k)
  BY DEF Takes, ParliamentInv, OutcomeInv, OutcomeChosen
\* A president writes a decree only after his whole quorum voted for it.
<1>2. ASSUME Counts(s, e, n, O), s.decree[e.num] # NoDecree, s.quorum \subseteq n.voters[e.num]
      PROVE  s.decree[e.num] \in ChosenNext(e.num)
  <2>1. /\ e.num \in Number /\ s.status = "polling" /\ n.status = "polling"
        /\ n.decree = s.decree /\ n.quorum = s.quorum /\ n.lastTried = s.lastTried
    BY <1>2 DEF Counts
  <2>2. PollsNext(p)
    BY <1>2, CountKeeps
  <2>3. s.quorum \in Quorum /\ \A a \in s.quorum :
          <<s.lastTried, s.decree[e.num]>> \in votes'[a][e.num]
    BY <1>0, <1>2, <2>1, <2>2, NodeTypes DEF PollsNext, Quorum
  <2>4. s.lastTried \in Ballot /\ s.decree[e.num] \in Decree
    BY <1>0, <1>2, <2>1, OwnBallot, NodeTypes, DecreeNo
  <2>. QED  BY <2>3, <2>4 DEF ChosenNext
<1>3. ASSUME NEW q \in Legislator, NEW k \in Number, nodes'[q].outcome[k] # NoDecree
      PROVE  nodes'[q].outcome[k] \in ChosenNext(k)
  <2>1. CASE nodes'[q].outcome[k] = nodes[q].outcome[k]
    BY <1>0, <1>1, <1>3, <2>1
  <2>2. CASE nodes'[q].outcome[k] # nodes[q].outcome[k]
    <3>1. q = p /\ n.outcome[k] # s.outcome[k]
      BY <1>0, <2>2
    <3>2. Collects(s, e, n, O) \/ Counts(s, e, n, O) \/ Learns(s, e, n, O)
      BY <1>0, <3>1 DEF Acts, Tries, Promises, Proposes, Casts, Forgets
    <3>3. CASE Collects(s, e, n, O)
      <4>1. e \in net /\ e.tag = "LastVote" /\ n.outcome[k] = e.known[k]
        BY <3>1, <3>3, FromNet DEF Collects
      <4>. QED  BY <1>0, <1>1, <1>3, <3>1, <4>1
    <3>4. CASE Counts(s, e, n, O)
      <4>1. /\ k = e.num /\ n.outcome[k] = s.decree[k] /\ s.decree[k] # NoDecree
            /\ s.quorum \subseteq n.voters[k]
        BY <3>1, <3>4 DEF Counts
      <4>. QED  BY <1>0, <1>2, <3>1, <3>4, <4>1
    <3>5. CASE Learns(s, e, n, O)
      <4>1. e \in net /\ e.tag = "Success" /\ k = e.num /\ n.outcome[k] = e.d
        BY <3>1, <3>5, FromNet DEF Learns
      <4>. QED  BY <1>0, <1>1, <3>1, <4>1
    <3>. QED  BY <3>2, <3>3, <3>4, <3>5
  <2>. QED  BY <2>1, <2>2
<1>4. ASSUME NEW m \in net', m.tag = "Success" PROVE m.d \in ChosenNext(m.num) /\ m.num \in Number
  <2>0. m.num \in Number
    BY <1>0, <1>4, MessageTypes
  <2>1. CASE m \in net
    BY <1>0, <1>1, <1>4, <2>0, <2>1
  <2>2. CASE m \in O
    <3>1. Counts(s, e, n, O)
      BY <1>4, <2>2, Sends
    <3>2. /\ m.num = e.num /\ m.d = s.decree[e.num] /\ s.decree[e.num] # NoDecree
          /\ s.quorum \subseteq n.voters[e.num]
      BY <2>2, <3>1 DEF Counts
    <3>. QED  BY <1>2, <2>0, <3>1, <3>2
  <2>. QED  BY <1>0, <2>1, <2>2
<1>5. ASSUME NEW m \in net', m.tag = "LastVote", NEW k \in Number, m.known[k] # NoDecree
      PROVE  m.known[k] \in ChosenNext(k)
  <2>1. CASE m \in net
    BY <1>0, <1>1, <1>5, <2>1
  <2>2. CASE m \in O
    <3>1. m.known[k] = s.outcome[k]
      BY <1>5, <2>2, Sends DEF Promises
    <3>. QED  BY <1>0, <1>1, <1>5, <3>1
  <2>. QED  BY <1>0, <2>1, <2>2
<1>. QED  BY <1>3, <1>4, <1>5, NextTerms DEF OutcomeInv, OutcomeChosen
=============================================================================
