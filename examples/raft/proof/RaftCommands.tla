---------------------------- MODULE RaftCommands ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Three more events of Step keep the invariant: a vote arrives, a client  *)
(* sends a command, and a server restarts.                                 *)
(***************************************************************************)
EXTENDS RaftEvents

\* A leader's step that elects nobody ends with AppendEntries.
LEMMA LeadGoes ==
  ASSUME NEW M, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap, NEW p \in Server,
         NEW g, ns \in [Server -> Node], ns[p] \in Node, ns[p].state = "Leader",
         g.state = "Leader", Holds(M, [ns EXCEPT ![p] = g], nt, el, inh, com, ap),
         NEW b, b = g \/ b = AdvanceCommit(g), NEW r, r = Lead(b)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE ms == [ns EXCEPT ![p] = g]
<1>1. ms[p] = g /\ [ms EXCEPT ![p] = r.node] = [ns EXCEPT ![p] = r.node]
  BY OverwriteTwice
<1>2. M \in [Term -> Seq(Entry)]
  BY DEF Holds
<1>. HIDE DEF ms
<1>3. Holds(M, [ms EXCEPT ![p] = r.node], nt \cup Range(r.out), el, inh,
            com \cup NewlyCommitted(r.node, nt, r.out), ap \cup NewlyApplied(ns[p], r.node))
  <2>1. Holds(M, ms, nt, el, inh, com, ap)
    BY DEF ms
  <2>2. ms[p].state = "Leader" /\ (b = ms[p] \/ b = AdvanceCommit(ms[p]))
    BY <1>1
  <2>. QED  BY <2>1, <2>2, LeaderEnds
<1>. QED  BY <1>1, <1>2, <1>3 DEF Goes, Ends, Elected, Inherited

LEMMA VoteGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e \in nt, e.to = p,
         e.tag = "RequestVoteResponse", NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            u == UpdateTerm(s, e.term)
            c == [u EXCEPT !.votesGranted = @ \cup {e.from}]
            w == Promote(c)
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ s.me = p /\ e \in Message
      /\ e.term \in Term /\ e.from \in Server /\ L \in [Term -> Seq(Entry)]
      /\ e.voteGranted => e = GrantMsg(e.from, p, e.term)
  BY HoldsTypes, MessageTypes
<1>1. r = IF u.state = "Candidate" /\ e.term = u.currentTerm /\ e.voteGranted
          THEN Lead(w) ELSE Quiet(u)
  BY DEF Step
<1>2. /\ u \in Node /\ u.me = p
      /\ u.state # "Follower" => u = s
  BY <1>0, UpdateIs
<1>3. Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap)
  BY <1>0, TermTaken
<1>. HIDE DEF u
<1>4. CASE ~ (u.state = "Candidate" /\ e.term = u.currentTerm /\ e.voteGranted)
  <2>1. r = Quiet(u) /\ (u.state = "Leader" => s.state = "Leader")
    BY <1>1, <1>2, <1>4
  <2>. QED  BY <1>0, <1>3, <2>1, RefusalGoes
<1>5. CASE u.state = "Candidate" /\ e.term = u.currentTerm /\ e.voteGranted
  <2>1. u = s /\ s.state = "Candidate" /\ r = Lead(w)
    BY <1>1, <1>2, <1>5
  <2>2. /\ c \in Node /\ c.me = p /\ c.log = s.log /\ c.currentTerm = s.currentTerm
        /\ c.votedFor = s.votedFor /\ c.commitIndex = s.commitIndex /\ c.state = "Candidate"
        /\ c.votesGranted = s.votesGranted \cup {e.from}
    BY <1>0, <1>2, <2>1 DEF Node
  <2>. HIDE DEF c
  <2>3. Holds(L, [ns EXCEPT ![p] = c], nt, el, inh, com, ap)
    <3>1. ServerOk(L, nt, el, p, s)
      BY HoldsTypes
    <3>2. Grant(nt, e.from, p, s.currentTerm)
      BY <1>0, <1>5, <2>1 DEF Grant
    <3>3. ServerOk(L, nt, el, p, c)
      BY <2>1, <2>2, <3>1, <3>2 DEF ServerOk
    <3>4. \A i \in 1..c.commitIndex : CommittedAt(com, c.log, i, c.currentTerm)
      BY <2>2 DEF Holds, IndexInv
    <3>5. c.currentTerm >= s.currentTerm
      BY <1>0, <2>2, NodeTypes, TermNat
    <3>. QED  BY <2>1, <2>2, <3>3, <3>4, <3>5, ServerMoves
  <2>. HIDE DEF w
  <2>4. CASE w = c
    <3>1. r = Quiet(c)
      BY <2>1, <2>2, <2>4 DEF Lead
    <3>. QED  BY <1>0, <2>2, <2>3, <3>1, RefusalGoes
  <2>5. CASE w # c
    <3>1. w.state = "Leader" /\ \E M \in [Term -> Seq(Entry)] :
                 Holds(M, [ns EXCEPT ![p] = w], nt, el \cup {<<w.currentTerm, p>>},
                       inh \cup Inherits(w), com, ap)
      BY <1>0, <2>2, <2>3, <2>5, Promoted DEF w
    <3>2. PICK M \in [Term -> Seq(Entry)] :
                 Holds(M, [ns EXCEPT ![p] = w], nt, el \cup {<<w.currentTerm, p>>},
                       inh \cup Inherits(w), com, ap)
      BY <3>1
    <3>. DEFINE ms == [ns EXCEPT ![p] = w]
                dl == el \cup {<<w.currentTerm, p>>}
                ih == inh \cup Inherits(w)
    <3>3. ms[p] = w /\ [ms EXCEPT ![p] = r.node] = [ns EXCEPT ![p] = r.node]
      BY <1>0, OverwriteTwice
    <3>4. Holds(M, ms, nt, dl, ih, com, ap)
      BY <3>2
    <3>. HIDE DEF ms, dl, ih
    <3>5. /\ r.node = w
          /\ Holds(M, [ms EXCEPT ![p] = r.node], nt \cup Range(r.out), dl, ih,
                   com \cup NewlyCommitted(r.node, nt, r.out), ap \cup NewlyApplied(s, r.node))
      <4>1. ms[p].state = "Leader" /\ r = Lead(ms[p])
        BY <2>1, <3>1, <3>3
      <4>. QED  BY <1>0, <3>3, <3>4, <4>1, LeaderEnds
    <3>6. Elected(p, s, r, el) = dl /\ Inherited(s, r, inh) = ih
      BY <2>1, <3>1, <3>5 DEF Elected, Inherited, dl, ih
    <3>. QED  BY <3>3, <3>5, <3>6 DEF Goes, Ends
  <2>. QED  BY <2>4, <2>5
<1>. QED  BY <1>4, <1>5

LEMMA CommandGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e \in LocalEvent,
         e.tag = "ClientRequest", NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            x == [term |-> s.currentTerm, val |-> e.v]
            g == [s EXCEPT !.log = Append(@, x)]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ L \in [Term -> Seq(Entry)]
      /\ [ns EXCEPT ![p] = s] = ns /\ x \in Entry
  BY HoldsTypes DEF LocalEvent, Entry
<1>1. CASE s.state = "Leader" /\ Len(s.log) < MaxLog
  <2>1. r = Lead(AdvanceCommit(g))
    BY <1>1 DEF Step
  <2>2. Appends(s, g, x) /\ g.state = "Leader"
    <3>1. s.log \in Seq(Entry) /\ Len(s.log) \in Nat
      BY <1>0, NodeTypes
    <3>2. Append(s.log, x) \in BSeq(Entry, MaxLog)
      BY <1>0, <1>1, <3>1, BSeqIs, Constants
    <3>. QED  BY <1>0, <1>1, <3>2 DEF Appends, Node
  <2>3. x.term = s.currentTerm
    OBVIOUS
  <2>. HIDE DEF g, x
  <2>4. Holds([L EXCEPT ![g.currentTerm] = g.log], [ns EXCEPT ![p] = g], nt, el, inh, com, ap)
    BY <1>0, <1>1, <2>2, <2>3, EntryAdded
  <2>. QED  BY <1>0, <1>1, <2>1, <2>2, <2>4, LeadGoes
<1>2. CASE ~ (s.state = "Leader" /\ Len(s.log) < MaxLog)
  <2>1. r = Quiet(s)
    BY <1>2 DEF Step
  <2>. QED  BY <1>0, <2>1, RefusalGoes
<1>. QED  BY <1>1, <1>2

LEMMA RestartGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e, e.tag = "Restart",
         NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            n == [Follow(s) EXCEPT !.commitIndex = 0]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ ServerOk(L, nt, el, p, s)
      /\ s.currentTerm \in Nat
  BY HoldsTypes
<1>1. r = Quiet(n)
  BY DEF Step
<1>2. /\ n \in Node /\ n.me = s.me /\ n.log = s.log /\ n.currentTerm = s.currentTerm
      /\ n.votedFor = s.votedFor /\ n.commitIndex = 0 /\ n.state = "Follower"
  BY <1>0, FollowIs, Constants DEF Node, Index
<1>. HIDE DEF n
<1>3. n.currentTerm >= s.currentTerm
  BY <1>0, <1>2
<1>4. /\ ServerOk(L, nt, el, p, n)
      /\ \A i \in 1..n.commitIndex : CommittedAt(com, n.log, i, n.currentTerm)
  BY <1>0, <1>2, <1>3, FollowerOk
<1>5. Holds(L, [ns EXCEPT ![p] = n], nt, el, inh, com, ap)
  BY <1>2, <1>3, <1>4, ServerMoves
<1>. QED  BY <1>0, <1>1, <1>2, <1>5, RefusalGoes
=============================================================================
