-------------------------- MODULE ParliamentSteps ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* What one step does: each event that changes something, as a relation    *)
(* between the legislator's state s, his next state n and the set O of the *)
(* messages he sends.                                                      *)
(***************************************************************************)
EXTENDS ParliamentMajorities

SameVotes(s, n) == n.prevBal = s.prevBal /\ n.prevDec = s.prevDec
SameSlip(s, n) ==
  /\ n.status = s.status /\ n.senders = s.senders /\ n.maxVote = s.maxVote
  /\ n.quorum = s.quorum /\ n.decree = s.decree /\ n.voters = s.voters

Tries(s, e, n, O) ==
  /\ e.tag = "TryNewBallot" /\ e.b \in Ballot /\ e.b > s.lastTried /\ Owner(e.b) = s.me
  /\ SameVotes(s, n) /\ n.outcome = s.outcome /\ n.nextBal = s.nextBal
  /\ n.lastTried = e.b /\ n.status = "trying" /\ n.senders = {}
  /\ \A k \in Number : n.maxVote[k] = NoVote /\ n.decree[k] = NoDecree /\ n.voters[k] = {}
  /\ \A m \in O : m.tag = "NextBallot" /\ m.b = e.b /\ m.n = Prefix(s)

Promises(s, e, n, O) ==
  /\ e.tag = "NextBallot" /\ e.b \in Ballot /\ e.b > s.nextBal /\ e.n \in OptNumber
  /\ SameVotes(s, n) /\ SameSlip(s, n) /\ n.outcome = s.outcome /\ n.lastTried = s.lastTried
  /\ n.nextBal = e.b
  /\ \A m \in O :
       /\ m.tag = "LastVote" /\ m.b = e.b /\ m.pst = s.me
       /\ \A k \in Number :
            /\ m.known[k] # NoDecree => m.known[k] = s.outcome[k]
            /\ k <= e.n \/ m.known[k] = s.outcome[k]
            /\ (k > e.n /\ s.outcome[k] = NoDecree) =>
                 m.vote[k].bal = s.prevBal[k] /\ m.vote[k].dec = s.prevDec[k]

Collects(s, e, n, O) ==
  /\ e.tag = "LastVote" /\ s.status = "trying" /\ e.b = s.lastTried /\ e.pst \in Legislator
  /\ SameVotes(s, n) /\ n.nextBal = s.nextBal /\ n.lastTried = s.lastTried
  /\ n.senders = s.senders \cup {e.pst} /\ n.decree = s.decree /\ n.voters = s.voters
  /\ \A k \in Number :
       /\ n.maxVote[k] = IF e.vote[k].bal > s.maxVote[k].bal THEN e.vote[k] ELSE s.maxVote[k]
       /\ n.outcome[k] = IF s.outcome[k] = NoDecree THEN e.known[k] ELSE s.outcome[k]
  /\ \/ n.status = "trying"
     \/ n.status = "polling" /\ n.quorum = n.senders /\ IsMajority(n.senders)
  /\ O = {}

Proposes(s, e, n, O) ==
  /\ e.tag = "Propose" /\ e.num \in Number /\ s.status = "polling" /\ s.lastTried # NoBallot
  /\ s.decree[e.num] = NoDecree /\ s.outcome[e.num] = NoDecree
  /\ SameVotes(s, n) /\ n.outcome = s.outcome /\ n.nextBal = s.nextBal
  /\ n.lastTried = s.lastTried /\ n.status = s.status /\ n.senders = s.senders
  /\ n.maxVote = s.maxVote /\ n.quorum = s.quorum /\ n.voters = s.voters
  /\ \A k \in Number : k # e.num => n.decree[k] = s.decree[k]
  /\ n.decree[e.num] \in Decree
  /\ s.maxVote[e.num].dec # NoDecree => n.decree[e.num] = s.maxVote[e.num].dec
  /\ (s.maxVote[e.num].dec = NoDecree /\ n.decree[e.num] # OliveDay) =>
       \A k \in Number : k > e.num => ~ Taken(s, k)
  /\ \A m \in O : /\ m.tag = "BeginBallot" /\ m.b = s.lastTried /\ m.num = e.num
                  /\ m.d = n.decree[e.num]

Casts(s, e, n, O) ==
  /\ e.tag = "BeginBallot" /\ e.num \in Number /\ e.b \in Ballot /\ e.d \in Decree
  /\ e.b = s.nextBal /\ e.b > s.prevBal[e.num]
  /\ SameSlip(s, n) /\ n.outcome = s.outcome /\ n.nextBal = s.nextBal
  /\ n.lastTried = s.lastTried
  /\ n.prevBal[e.num] = e.b /\ n.prevDec[e.num] = e.d
  /\ \A k \in Number : k # e.num =>
       n.prevBal[k] = s.prevBal[k] /\ n.prevDec[k] = s.prevDec[k]
  /\ \A m \in O : m.tag = "Voted" /\ m.b = e.b /\ m.num = e.num /\ m.pst = s.me

Counts(s, e, n, O) ==
  /\ e.tag = "Voted" /\ e.num \in Number /\ e.pst \in Legislator
  /\ s.status = "polling" /\ e.b = s.lastTried
  /\ SameVotes(s, n) /\ n.nextBal = s.nextBal /\ n.lastTried = s.lastTried
  /\ n.status = s.status /\ n.senders = s.senders /\ n.maxVote = s.maxVote
  /\ n.quorum = s.quorum /\ n.decree = s.decree
  /\ n.voters[e.num] = s.voters[e.num] \cup {e.pst}
  /\ \A k \in Number : k # e.num => n.voters[k] = s.voters[k] /\ n.outcome[k] = s.outcome[k]
  /\ \/ n.outcome[e.num] = s.outcome[e.num] /\ O = {}
     \/ /\ s.outcome[e.num] = NoDecree /\ n.outcome[e.num] = s.decree[e.num]
        /\ s.decree[e.num] # NoDecree /\ s.quorum \subseteq n.voters[e.num]
        /\ \A m \in O : m.tag = "Success" /\ m.num = e.num /\ m.d = s.decree[e.num]

Learns(s, e, n, O) ==
  /\ e.tag = "Success" /\ e.num \in Number
  /\ SameVotes(s, n) /\ SameSlip(s, n) /\ n.nextBal = s.nextBal /\ n.lastTried = s.lastTried
  /\ s.outcome[e.num] = NoDecree /\ n.outcome[e.num] = e.d
  /\ \A k \in Number : k # e.num => n.outcome[k] = s.outcome[k]
  /\ O = {}

Forgets(s, e, n, O) ==
  /\ e.tag = "Forget"
  /\ SameVotes(s, n) /\ n.outcome = s.outcome /\ n.nextBal = s.nextBal
  /\ n.lastTried = s.lastTried /\ n.status = "idle"
  /\ \A k \in Number : n.decree[k] = NoDecree
  /\ O = {}

Acts(s, e, n, O) ==
  \/ Tries(s, e, n, O) \/ Promises(s, e, n, O) \/ Collects(s, e, n, O)
  \/ Proposes(s, e, n, O) \/ Casts(s, e, n, O) \/ Counts(s, e, n, O)
  \/ Learns(s, e, n, O) \/ Forgets(s, e, n, O)

-----------------------------------------------------------------------------
(***************************************************************************)
(* Each event of Step is one of these, or changes and sends nothing.       *)
(***************************************************************************)
Nothing(s, r) == r.node = s /\ Range(r.out) = {}
Does(s, e, r) == /\ r.node \in Node /\ r.node.me = s.me /\ Range(r.out) \subseteq Message
                 /\ Acts(s, e, r.node, Range(r.out))

LEMMA QuietRange == \A s : Nothing(s, Quiet(s))
BY DEF Nothing, Quiet, Range

LEMMA BlankIs ==
  ASSUME NEW s \in Node
  PROVE  /\ Blank(s) \in Node
         /\ Blank(s).me = s.me /\ Blank(s).outcome = s.outcome
         /\ Blank(s).lastTried = s.lastTried /\ Blank(s).nextBal = s.nextBal
         /\ Blank(s).prevBal = s.prevBal /\ Blank(s).prevDec = s.prevDec
         /\ Blank(s).status = "idle" /\ Blank(s).senders = {}
         /\ \A k \in Number : /\ Blank(s).maxVote[k] = NoVote /\ Blank(s).decree[k] = NoDecree
                              /\ Blank(s).voters[k] = {}
BY DEF Node, Blank, Vote, NoVote, OptBallot, OptDecree, Status

LEMMA TryStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "TryNewBallot"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.b \in Ballot
  BY LocalTypes, MessageTags DEF Event
<1>2. CASE e.b > s.lastTried /\ Owner(e.b) = s.me
  <2>. DEFINE n == [Blank(s) EXCEPT !.lastTried = e.b, !.status = "trying"]
              msg(q) == [tag |-> "NextBallot", to |-> q, b |-> e.b, n |-> Prefix(s)]
              o == [k \in 1..N |-> msg(k - 1)]
  <2>1. Step(s, e) = [node |-> n, out |-> o]
    BY <1>2 DEF Step
  <2>2. n \in Node
    BY <1>1, BlankIs, BallotInt DEF Node, Status
  <2>3. Range(o) \subseteq Message /\ \A m \in Range(o) : \E q \in Legislator : m = msg(q)
    <3>1. \A k \in 1..N : k - 1 \in Legislator
      BY Constants DEF Legislator
    <3>2. \A q \in Legislator : msg(q) \in Message
      BY <1>1, PrefixIs DEF Message
    <3>. QED  BY <3>1, <3>2 DEF Range
  <2>4. Tries(s, e, n, Range(o))
    <3>1. /\ n.lastTried = e.b /\ n.status = "trying" /\ n.senders = {}
          /\ n.prevBal = s.prevBal /\ n.prevDec = s.prevDec /\ n.outcome = s.outcome
          /\ n.nextBal = s.nextBal /\ n.maxVote = Blank(s).maxVote
          /\ n.decree = Blank(s).decree /\ n.voters = Blank(s).voters
      BY BlankIs DEF Node
    <3>. QED  BY <1>1, <1>2, <2>3, <3>1, BlankIs DEF Tries, SameVotes
  <2>5. n.me = s.me
    BY BlankIs DEF Node
  <2>. QED  BY <2>1, <2>2, <2>3, <2>4, <2>5 DEF Does, Acts
<1>3. CASE ~ (e.b > s.lastTried /\ Owner(e.b) = s.me)
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA PromiseStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "NextBallot"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.b \in Ballot /\ e.n \in OptNumber
  BY LocalTypes, MessageTypes DEF Event
<1>2. CASE e.b > s.nextBal
  <2>. DEFINE n == [s EXCEPT !.nextBal = e.b]
              v == [k \in Number |-> Reported(s, e.n, k)]
              w == [k \in Number |-> Known(s, e.n, k)]
              m == [tag |-> "LastVote", to |-> Owner(e.b), b |-> e.b, pst |-> s.me,
                    vote |-> v, known |-> w]
  <2>1. Step(s, e) = [node |-> n, out |-> <<m>>]
    BY <1>2 DEF Step, Send
  <2>2. n \in Node /\ n.me = s.me
    BY <1>1, BallotInt DEF Node
  <2>3. \A k \in Number : v[k] \in Vote /\ w[k] \in OptDecree
    BY NodeTypes DEF Reported, Known, Vote, NoVote, OptBallot, OptDecree
  <2>4. m \in Message
    <3>1. v \in [Number -> Vote] /\ w \in [Number -> OptDecree]
      BY <2>3
    <3>2. Owner(e.b) \in Legislator /\ s.me \in Legislator
      BY <1>1, BallotInt, OwnerType, NodeTypes
    <3>. HIDE DEF v, w
    <3>. QED  BY <1>1, <3>1, <3>2 DEF Message
  <2>5. Range(<<m>>) = {m}
    BY DEF Range
  <2>6. \A k \in Number :
          /\ w[k] # NoDecree => w[k] = s.outcome[k]
          /\ k <= e.n \/ w[k] = s.outcome[k]
          /\ (k > e.n /\ s.outcome[k] = NoDecree) =>
               v[k].bal = s.prevBal[k] /\ v[k].dec = s.prevDec[k]
    BY <1>1, NumberInt, Constants DEF Reported, Known
  <2>7. Promises(s, e, n, {m})
    BY <1>1, <1>2, <2>6 DEF Promises, SameVotes, SameSlip, Node
  <2>. QED  BY <2>1, <2>2, <2>4, <2>5, <2>7 DEF Does, Acts
<1>3. CASE ~ (e.b > s.nextBal)
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA CollectStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "LastVote"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. /\ e.b \in Ballot /\ e.pst \in Legislator
      /\ e.vote \in [Number -> Vote] /\ e.known \in [Number -> OptDecree]
  BY LocalTypes, MessageTypes DEF Event
<1>2. CASE s.status = "trying" /\ e.b = s.lastTried
  <2>. DEFINE mv == [k \in Number |-> IF e.vote[k].bal > s.maxVote[k].bal
                                      THEN e.vote[k] ELSE s.maxVote[k]]
              oc == [k \in Number |-> IF s.outcome[k] = NoDecree
                                      THEN e.known[k] ELSE s.outcome[k]]
              t == [s EXCEPT !.senders = @ \cup {e.pst}, !.maxVote = mv, !.outcome = oc]
              u == [t EXCEPT !.status = "polling", !.quorum = t.senders]
  <2>1. Step(s, e) = IF IsMajority(t.senders) THEN Quiet(u) ELSE Quiet(t)
    BY <1>2 DEF Step
  <2>2. mv \in [Number -> Vote] /\ oc \in [Number -> OptDecree]
    BY <1>1, NodeTypes
  <2>3. /\ \A k \in Number : mv[k] = IF e.vote[k].bal > s.maxVote[k].bal
                                     THEN e.vote[k] ELSE s.maxVote[k]
        /\ \A k \in Number : oc[k] = IF s.outcome[k] = NoDecree
                                     THEN e.known[k] ELSE s.outcome[k]
    OBVIOUS
  <2>. HIDE DEF mv, oc
  <2>4. /\ t \in Node /\ t.me = s.me /\ t.senders = s.senders \cup {e.pst}
        /\ t.maxVote = mv /\ t.outcome = oc /\ t.status = "trying"
        /\ t.prevBal = s.prevBal /\ t.prevDec = s.prevDec /\ t.nextBal = s.nextBal
        /\ t.lastTried = s.lastTried /\ t.decree = s.decree /\ t.voters = s.voters
    BY <1>1, <1>2, <2>2 DEF Node
  <2>. HIDE DEF t
  <2>5. /\ u \in Node /\ u.me = t.me /\ u.senders = t.senders /\ u.quorum = t.senders
        /\ u.maxVote = t.maxVote /\ u.outcome = t.outcome /\ u.status = "polling"
        /\ u.prevBal = t.prevBal /\ u.prevDec = t.prevDec /\ u.nextBal = t.nextBal
        /\ u.lastTried = t.lastTried /\ u.decree = t.decree /\ u.voters = t.voters
    BY <2>4 DEF Node, Status
  <2>. HIDE DEF u
  <2>6. CASE IsMajority(t.senders)
    <3>1. Collects(s, e, u, {})
      BY <1>1, <1>2, <2>3, <2>4, <2>5, <2>6 DEF Collects, SameVotes
    <3>. QED  BY <2>1, <2>4, <2>5, <2>6, <3>1, QuietRange DEF Does, Acts, Quiet, Nothing
  <2>7. CASE ~ IsMajority(t.senders)
    <3>1. Collects(s, e, t, {})
      BY <1>1, <1>2, <2>3, <2>4 DEF Collects, SameVotes
    <3>. QED  BY <2>1, <2>4, <2>7, <3>1, QuietRange DEF Does, Acts, Quiet, Nothing
  <2>. QED  BY <2>6, <2>7
<1>3. CASE ~ (s.status = "trying" /\ e.b = s.lastTried)
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA ProposeStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "Propose"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.num \in Number /\ e.d \in Decree
  BY LocalTypes, MessageTags DEF Event
<1>. DEFINE d == IF s.maxVote[e.num].dec # NoDecree THEN s.maxVote[e.num].dec
                 ELSE IF \E k \in Number : k > e.num /\ Taken(s, k) THEN OliveDay
                 ELSE IF /\ e.d # OliveDay
                         /\ \A k \in Number : k < e.num => Taken(s, k)
                 THEN e.d ELSE NoDecree
            G == /\ s.status = "polling" /\ s.lastTried # NoBallot
                 /\ s.decree[e.num] = NoDecree /\ s.outcome[e.num] = NoDecree
                 /\ d # NoDecree
            n == [s EXCEPT !.decree[e.num] = d]
            msg(q) == [tag |-> "BeginBallot", to |-> q, b |-> s.lastTried, q |-> s.quorum,
                       num |-> e.num, d |-> d]
            o == [k \in 1..N |-> msg(k - 1)]
<1>2. /\ d \in OptDecree
      /\ s.maxVote[e.num].dec # NoDecree => d = s.maxVote[e.num].dec
      /\ (s.maxVote[e.num].dec = NoDecree /\ d # OliveDay /\ d # NoDecree) =>
           \A k \in Number : k > e.num => ~ Taken(s, k)
  BY <1>1, NodeTypes, Constants DEF Vote, OptDecree, Decree, OliveDay
<1>3. Step(s, e) = IF G THEN [node |-> n, out |-> o] ELSE Quiet(s)
  BY DEF Step
<1>. HIDE DEF d
<1>4. CASE G
  <2>1. d \in Decree
    BY <1>2, <1>4, DecreeNo
  <2>2. /\ n \in Node /\ n.me = s.me /\ n.decree[e.num] = d
        /\ \A k \in Number : k # e.num => n.decree[k] = s.decree[k]
        /\ SameVotes(s, n) /\ n.outcome = s.outcome /\ n.nextBal = s.nextBal
        /\ n.lastTried = s.lastTried /\ n.status = s.status /\ n.senders = s.senders
        /\ n.maxVote = s.maxVote /\ n.quorum = s.quorum /\ n.voters = s.voters
    BY <1>1, <1>2 DEF Node, SameVotes
  <2>3. Range(o) \subseteq Message /\ \A m \in Range(o) : \E q \in Legislator : m = msg(q)
    <3>1. \A k \in 1..N : k - 1 \in Legislator
      BY Constants DEF Legislator
    <3>2. s.lastTried \in Ballot /\ s.quorum \in SUBSET Legislator
      BY <1>4, NodeTypes, BallotInt
    <3>3. \A q \in Legislator : msg(q) \in Message
      BY <1>1, <2>1, <3>2 DEF Message
    <3>. QED  BY <3>1, <3>3 DEF Range
  <2>. HIDE DEF n, o
  <2>4. Proposes(s, e, n, Range(o))
    BY <1>1, <1>2, <1>4, <2>1, <2>2, <2>3, DecreeNo DEF Proposes
  <2>. QED  BY <1>3, <1>4, <2>2, <2>3, <2>4 DEF Does, Acts
<1>5. CASE ~ G
  BY <1>3, <1>5, QuietRange
<1>. QED  BY <1>4, <1>5

LEMMA CastStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "BeginBallot"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.num \in Number /\ e.b \in Ballot /\ e.d \in Decree
  BY LocalTypes, MessageTypes DEF Event
<1>2. CASE s.me \in e.q /\ e.b = s.nextBal /\ e.b > s.prevBal[e.num]
  <2>. DEFINE n == [s EXCEPT !.prevBal[e.num] = e.b, !.prevDec[e.num] = e.d]
              m == [tag |-> "Voted", to |-> Owner(e.b), b |-> e.b, num |-> e.num,
                    pst |-> s.me]
  <2>1. Step(s, e) = [node |-> n, out |-> <<m>>]
    BY <1>2 DEF Step, Send
  <2>2. e.b \in OptBallot /\ e.d \in OptDecree
    BY <1>1 DEF OptBallot, OptDecree
  <2>3. /\ n \in Node /\ n.me = s.me /\ SameSlip(s, n) /\ n.outcome = s.outcome
        /\ n.nextBal = s.nextBal /\ n.lastTried = s.lastTried
        /\ n.prevBal[e.num] = e.b /\ n.prevDec[e.num] = e.d
        /\ \A k \in Number : k # e.num =>
             n.prevBal[k] = s.prevBal[k] /\ n.prevDec[k] = s.prevDec[k]
    BY <1>1, <2>2 DEF Node, SameSlip
  <2>4. m \in Message
    BY <1>1, BallotInt, OwnerType, NodeTypes DEF Message
  <2>5. Range(<<m>>) = {m}
    BY DEF Range
  <2>6. Casts(s, e, n, {m})
    BY <1>1, <1>2, <2>3 DEF Casts
  <2>. QED  BY <2>1, <2>3, <2>4, <2>5, <2>6 DEF Does, Acts
<1>3. CASE ~ (s.me \in e.q /\ e.b = s.nextBal /\ e.b > s.prevBal[e.num])
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA CountStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "Voted"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.num \in Number /\ e.pst \in Legislator /\ e.b \in Ballot
  BY LocalTypes, MessageTypes DEF Event
<1>2. CASE s.status = "polling" /\ e.b = s.lastTried
  <2>. DEFINE t == [s EXCEPT !.voters[e.num] = @ \cup {e.pst}]
              G == /\ t.outcome[e.num] = NoDecree /\ t.decree[e.num] # NoDecree
                   /\ t.quorum \subseteq t.voters[e.num]
              u == [t EXCEPT !.outcome[e.num] = t.decree[e.num]]
              msg(q) == [tag |-> "Success", to |-> q, num |-> e.num, d |-> t.decree[e.num]]
              o == [k \in 1..N |-> msg(k - 1)]
  <2>1. Step(s, e) = IF G THEN [node |-> u, out |-> o] ELSE Quiet(t)
    BY <1>2 DEF Step
  <2>2. /\ t \in Node /\ t.me = s.me /\ SameVotes(s, t) /\ t.outcome = s.outcome
        /\ t.nextBal = s.nextBal /\ t.lastTried = s.lastTried /\ t.status = s.status
        /\ t.senders = s.senders /\ t.maxVote = s.maxVote /\ t.quorum = s.quorum
        /\ t.decree = s.decree /\ t.voters[e.num] = s.voters[e.num] \cup {e.pst}
        /\ \A k \in Number : k # e.num => t.voters[k] = s.voters[k]
    BY <1>1 DEF Node, SameVotes
  <2>. HIDE DEF t
  <2>3. CASE G
    <3>1. /\ u \in Node /\ u.me = t.me /\ SameVotes(t, u) /\ u.nextBal = t.nextBal
          /\ u.lastTried = t.lastTried /\ SameSlip(t, u)
          /\ u.outcome[e.num] = t.decree[e.num]
          /\ \A k \in Number : k # e.num => u.outcome[k] = t.outcome[k]
      BY <1>1, <2>2 DEF Node, SameVotes, SameSlip
    <3>2. Range(o) \subseteq Message /\ \A m \in Range(o) : \E q \in Legislator : m = msg(q)
      <4>1. \A k \in 1..N : k - 1 \in Legislator
        BY Constants DEF Legislator
      <4>2. t.decree[e.num] \in Decree
        BY <1>1, <2>2, <2>3, NodeTypes, DecreeNo
      <4>3. \A q \in Legislator : msg(q) \in Message
        BY <1>1, <4>2 DEF Message
      <4>. QED  BY <4>1, <4>3 DEF Range
    <3>. HIDE DEF u, o
    <3>3. Counts(s, e, u, Range(o))
      BY <1>1, <1>2, <2>2, <2>3, <3>1, <3>2 DEF Counts, SameVotes, SameSlip
    <3>. QED  BY <2>1, <2>2, <2>3, <3>1, <3>2, <3>3 DEF Does, Acts
  <2>4. CASE ~ G
    <3>1. Counts(s, e, t, {})
      BY <1>1, <1>2, <2>2 DEF Counts
    <3>. QED  BY <2>1, <2>2, <2>4, <3>1, QuietRange DEF Does, Acts, Quiet, Nothing
  <2>. QED  BY <2>3, <2>4
<1>3. CASE ~ (s.status = "polling" /\ e.b = s.lastTried)
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA LearnStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "Success"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. e.num \in Number /\ e.d \in Decree
  BY LocalTypes, MessageTypes DEF Event
<1>2. CASE s.outcome[e.num] = NoDecree
  <2>. DEFINE n == [s EXCEPT !.outcome[e.num] = e.d]
  <2>1. Step(s, e) = Quiet(n)
    BY <1>2 DEF Step
  <2>2. /\ n \in Node /\ n.me = s.me /\ SameVotes(s, n) /\ SameSlip(s, n)
        /\ n.nextBal = s.nextBal /\ n.lastTried = s.lastTried /\ n.outcome[e.num] = e.d
        /\ \A k \in Number : k # e.num => n.outcome[k] = s.outcome[k]
    BY <1>1 DEF Node, SameVotes, SameSlip, OptDecree
  <2>3. Learns(s, e, n, {})
    BY <1>1, <1>2, <2>2 DEF Learns
  <2>. QED  BY <2>1, <2>2, <2>3, QuietRange DEF Does, Acts, Quiet, Nothing
<1>3. CASE s.outcome[e.num] # NoDecree
  BY <1>3, QuietRange DEF Step
<1>. QED  BY <1>2, <1>3

LEMMA ForgetStep ==
  ASSUME NEW s \in Node, NEW e \in Event, e.tag = "Forget"
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
<1>1. Step(s, e) = Quiet(Blank(s))
  BY DEF Step
<1>2. Forgets(s, e, Blank(s), {})
  BY BlankIs DEF Forgets, SameVotes
<1>. QED  BY <1>1, <1>2, BlankIs, QuietRange DEF Does, Acts, Quiet, Nothing

LEMMA StepActs ==
  ASSUME NEW s \in Node, NEW e \in Event
  PROVE  Nothing(s, Step(s, e)) \/ Does(s, e, Step(s, e))
BY TryStep, PromiseStep, CollectStep, ProposeStep, CastStep, CountStep, LearnStep, ForgetStep,
   LocalTypes, MessageTags DEF Event

=============================================================================
