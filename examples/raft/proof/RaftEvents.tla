----------------------------- MODULE RaftEvents -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Two events of Step keep the invariant, as chains of the small steps: a  *)
(* timeout, and a request for a vote.                                      *)
(***************************************************************************)
EXTENDS RaftSteps

\* The table of leaders' logs after the step of some server to result r.
Goes(ns, nt, el, inh, com, ap, p, r) ==
  \E M \in [Term -> Seq(Entry)] : Ends(M, ns, nt, el, inh, com, ap, p, r)

\* A step whose messages are harmless and that elects nobody.
LEMMA QuietGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap, NEW p \in Server,
         NEW r, ns \in [Server -> Node],
         Holds(L, [ns EXCEPT ![p] = r.node], nt, el, inh, com, ap),
         r.node.state = "Leader" => ns[p].state = "Leader",
         \A j \in 1..Len(r.out) : \A l, q, t, k : r.out[j] # Ack(l, q, t, k),
         \A m \in Range(r.out) :
           Harmless(L, [ns EXCEPT ![p] = r.node], el,
                    com \cup NewlyCommitted(r.node, nt, r.out), m)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE ms == [ns EXCEPT ![p] = r.node]
<1>1. ms[p] = r.node /\ ns[p] \in Node /\ L \in [Term -> Seq(Entry)]
  BY HoldsTypes
<1>. HIDE DEF ms
<1>2. Holds(L, ms, nt, el, inh, com, ap)
  BY DEF ms
<1>3. Holds(L, ms, nt \cup Range(r.out), el, inh, com \cup NewlyCommitted(ms[p], nt, r.out),
            ap \cup NewlyApplied(ns[p], ms[p]))
  <2>1. \A m \in Range(r.out) : Harmless(L, ms, el, com \cup NewlyCommitted(ms[p], nt, r.out), m)
    BY <1>1 DEF ms
  <2>. QED  BY <1>1, <1>2, <2>1, QuietEnds
<1>. QED  BY <1>1, <1>3 DEF Goes, Ends, Elected, Inherited, ms

LEMMA NothingSent ==
  /\ Range(<<>>) = {} /\ Len(<<>>) = 0 /\ \A x : Len(<<x>>) = 1 /\ <<x>>[1] = x
  /\ \A x : Range(<<x>>) = {x}
BY RangeIs

-----------------------------------------------------------------------------
PromoteFields(c, w) ==
  /\ w \in Node /\ w.me = c.me /\ w.log = c.log /\ w.currentTerm = c.currentTerm
  /\ w.votedFor = c.votedFor /\ w.commitIndex = c.commitIndex

LEMMA PromoteIs ==
  ASSUME NEW c \in Node, c.state = "Candidate", NEW w, w = Promote(c)
  PROVE  /\ PromoteFields(c, w)
         /\ \/ w = c /\ ~ IsMajority(c.votesGranted)
            \/ /\ IsMajority(c.votesGranted) /\ w.state = "Leader"
               /\ \A q \in Server : w.matchIndex[q] = 0
<1>1. CASE IsMajority(c.votesGranted)
  <2>1. w = [c EXCEPT !.state = "Leader", !.votesGranted = {},
                      !.nextIndex = [q \in Server |-> Len(c.log) + 1],
                      !.matchIndex = [q \in Server |-> 0]]
    BY <1>1 DEF Promote
  <2>2. /\ Len(c.log) + 1 \in 1..(MaxLog + 1) /\ 0 \in Index
    BY NodeTypes, Constants DEF Index
  <2>. QED  BY <1>1, <2>1, <2>2 DEF PromoteFields, Node, Role
<1>2. CASE ~ IsMajority(c.votesGranted)
  BY <1>2 DEF Promote, PromoteFields
<1>. QED  BY <1>1, <1>2

\* A candidate c in the place of p becomes leader if a majority voted for it.
LEMMA Promoted ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap, NEW p \in Server,
         NEW c \in Node, ns \in [Server -> Node], c.state = "Candidate",
         Holds(L, [ns EXCEPT ![p] = c], nt, el, inh, com, ap),
         NEW w, w = Promote(c)
  PROVE  \/ w = c
         \/ /\ w.state = "Leader"
            /\ \E M \in [Term -> Seq(Entry)] :
                 Holds(M, [ns EXCEPT ![p] = w], nt, el \cup {<<w.currentTerm, p>>},
                       inh \cup Inherits(w), com, ap)
<1>1. [ns EXCEPT ![p] = c][p] = c /\ [[ns EXCEPT ![p] = c] EXCEPT ![p] = w] = [ns EXCEPT ![p] = w]
  BY OverwriteTwice
<1>2. ASSUME w # c
      PROVE  Becomes(p, c, w) /\ IsMajority(c.votesGranted) /\ w.state = "Leader"
  BY <1>2, PromoteIs DEF Becomes, PromoteFields
<1>3. ASSUME w # c
      PROVE  Holds([L EXCEPT ![w.currentTerm] = w.log], [ns EXCEPT ![p] = w], nt,
                   el \cup {<<w.currentTerm, p>>}, inh \cup Inherits(w), com, ap)
  BY <1>1, <1>2, <1>3, LeaderElected
<1>4. ASSUME w # c PROVE [L EXCEPT ![w.currentTerm] = w.log] \in [Term -> Seq(Entry)]
  BY <1>3, <1>4 DEF Holds
<1>. QED  BY <1>2, <1>3, <1>4

-----------------------------------------------------------------------------
LEMMA TimeoutGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e, e.tag = "Timeout",
         NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            c == [s EXCEPT !.currentTerm = @ + 1, !.state = "Candidate",
                           !.votedFor = s.me, !.votesGranted = {s.me}]
            w == Promote(c)
            out == [i \in 1..(N - 1) |-> RequestVote(w, Other(s.me, i))]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ s.me = p /\ ServerOk(L, nt, el, p, s)
      /\ L \in [Term -> Seq(Entry)] /\ s.currentTerm \in Nat /\ s.log \in Seq(Entry)
      /\ [ns EXCEPT ![p] = s] = ns
  BY HoldsTypes
<1>1. CASE s.state # "Leader" /\ s.currentTerm < MaxTerm
  <2>1. r = [node |-> w, out |-> out]
    BY <1>1 DEF Step
  <2>2. /\ c \in Node /\ c.me = p /\ c.log = s.log /\ c.currentTerm = s.currentTerm + 1
        /\ c.state = "Candidate" /\ c.votedFor = p /\ c.votesGranted = {p}
        /\ c.commitIndex = s.commitIndex
    BY <1>0, <1>1, Constants DEF Node, Term, Role, OptServer
  <2>. HIDE DEF c
  <2>3. ServerOk(L, nt, el, p, c)
    <3>1. \A i \in 1..Len(s.log) : s.log[i].term \in Nat
      BY <1>0, EntryIs, TermNat
    <3>. QED  BY <1>0, <2>2, <3>1 DEF ServerOk
  <2>4. \A i \in 1..c.commitIndex : CommittedAt(com, c.log, i, c.currentTerm)
    <3>1. \A i \in 1..s.commitIndex : CommittedAt(com, s.log, i, s.currentTerm)
      BY DEF Holds, IndexInv
    <3>. QED  BY <1>0, <2>2, <3>1, TermNat DEF CommittedAt
  <2>5. Holds(L, [ns EXCEPT ![p] = c], nt, el, inh, com, ap)
    <3>1. c.currentTerm >= s.currentTerm /\ c.currentTerm # s.currentTerm
      BY <1>0, <2>2
    <3>. QED  BY <2>2, <2>3, <2>4, <3>1, ServerMoves
  <2>6. /\ PromoteFields(c, w) /\ w \in Node /\ w.log \in Seq(Entry) /\ w.currentTerm \in Term
        /\ w.state = "Candidate" \/ w.state = "Leader"
    BY <2>2, PromoteIs, NodeTypes DEF PromoteFields
  <2>7. \A M, dl, cm : \A m \in Range(out) : Harmless(M, [ns EXCEPT ![p] = w], dl, cm, m)
    <3>. SUFFICES ASSUME NEW M, NEW dl, NEW cm, NEW i \in 1..(N - 1)
                  PROVE  Harmless(M, [ns EXCEPT ![p] = w], dl, cm, RequestVote(w, Other(s.me, i)))
      BY DEF Range
    <3>. DEFINE q == Other(s.me, i)
                m == RequestVote(w, q)
    <3>1. q \in Server /\ w.me = p
      BY <1>0, <2>2, <2>6, OtherType DEF PromoteFields
    <3>2. /\ m.tag = "RequestVote" /\ m.candidateId = p /\ m.term = w.currentTerm
          /\ m.lastLogIndex = Len(w.log) /\ m.lastLogTerm = LastTerm(w.log)
      BY <3>1 DEF RequestVote
    <3>3. Len(w.log) \in Index /\ LastTerm(w.log) \in Term
      BY <2>6, NodeTypes, EntryIs, Constants DEF Index, Term, LastTerm
    <3>4. m \in Message
      BY <2>6, <3>1, <3>3 DEF Message, RequestVote
    <3>5. [ns EXCEPT ![p] = w][p] = w /\ w.currentTerm >= w.currentTerm
      BY <1>0, <2>6, TermNat
    <3>. HIDE DEF m, w
    <3>. QED  BY <3>2, <3>4, <3>5 DEF Harmless, GrantMsg, Ack, m
  <2>8. \A j \in 1..Len(out) : \A l, q, t, k : out[j] # Ack(l, q, t, k)
    BY Constants DEF RequestVote, Ack
  <2>. HIDE DEF w, out
  <2>9. CASE w = c
    <3>1. r.node = c /\ r.out = out /\ c.state # "Leader"
      BY <2>1, <2>2, <2>9
    <3>. QED  BY <1>0, <2>5, <2>7, <2>8, <2>9, <3>1, QuietGoes
  <2>10. CASE w # c
    <3>1. w.state = "Leader" /\ \E M \in [Term -> Seq(Entry)] :
                 Holds(M, [ns EXCEPT ![p] = w], nt, el \cup {<<w.currentTerm, p>>},
                       inh \cup Inherits(w), com, ap)
      BY <1>0, <2>2, <2>5, <2>10, Promoted DEF w
    <3>2. PICK M \in [Term -> Seq(Entry)] :
                 Holds(M, [ns EXCEPT ![p] = w], nt, el \cup {<<w.currentTerm, p>>},
                       inh \cup Inherits(w), com, ap)
      BY <3>1
    <3>3. [ns EXCEPT ![p] = w][p] = w
      BY <1>0
    <3>4. Holds(M, [ns EXCEPT ![p] = w], nt \cup Range(out), el \cup {<<w.currentTerm, p>>},
                inh \cup Inherits(w), com \cup NewlyCommitted(w, nt, out),
                ap \cup NewlyApplied(s, w))
      <4>. DEFINE ms == [ns EXCEPT ![p] = w]
                  dl == el \cup {<<w.currentTerm, p>>}
                  ih == inh \cup Inherits(w)
      <4>1. ms[p] = w /\ Holds(M, ms, nt, dl, ih, com, ap)
        BY <3>2, <3>3
      <4>2. \A m \in Range(out) : Harmless(M, ms, dl, com \cup NewlyCommitted(ms[p], nt, out), m)
        BY <2>7
      <4>. HIDE DEF ms, dl, ih
      <4>3. Holds(M, ms, nt \cup Range(out), dl, ih, com \cup NewlyCommitted(ms[p], nt, out),
                  ap \cup NewlyApplied(s, ms[p]))
        <5>1. \A l, q \in Server, k \in Index, j \in 1..Len(out) :
                out[j] = Ack(l, q, ms[p].currentTerm, k) => Ack(l, q, ms[p].currentTerm, k) \in nt
          BY <2>8
        <5>. QED  BY <1>0, <4>1, <4>2, <5>1, QuietEnds
      <4>. QED  BY <4>1, <4>3 DEF ms, dl, ih
    <3>. QED  BY <1>1, <2>1, <3>1, <3>4 DEF Goes, Ends, Elected, Inherited
  <2>. QED  BY <2>9, <2>10
<1>2. CASE ~ (s.state # "Leader" /\ s.currentTerm < MaxTerm)
  <2>1. r.node = s /\ r.out = <<>>
    BY <1>2 DEF Step, Quiet
  <2>. QED  BY <1>0, <2>1, QuietGoes, NothingSent
<1>. QED  BY <1>1, <1>2

-----------------------------------------------------------------------------
\* A response that refuses, from server p in term t.
Refuses(p, t, m) ==
  /\ m \in Message /\ m.term = t
  /\ \/ m.tag = "RequestVoteResponse" /\ m.voteGranted = FALSE
     \/ m.tag = "AppendEntriesResponse" /\ m.success = FALSE

LEMMA RefusalHarmless ==
  ASSUME NEW p, NEW t, NEW m, Refuses(p, t, m)
  PROVE  \A L, ns, el, com : Harmless(L, ns, el, com, m)
BY DEF Refuses, Harmless, GrantMsg, Ack

LEMMA RefusalGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap, NEW p \in Server,
         NEW r, ns \in [Server -> Node], NEW u, NEW t,
         Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap),
         u.state = "Leader" => ns[p].state = "Leader",
         r = Quiet(u) \/ \E m : r = Send(u, m) /\ Refuses(p, t, m)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>1. CASE r = Quiet(u)
  <2>1. r.node = u /\ r.out = <<>>
    BY <1>1 DEF Quiet
  <2>. QED  BY <2>1, QuietGoes, NothingSent
<1>2. ASSUME NEW m, r = Send(u, m), Refuses(p, t, m) PROVE Goes(ns, nt, el, inh, com, ap, p, r)
  <2>1. r.node = u /\ r.out = <<m>>
    BY <1>2 DEF Send
  <2>2. \A l, q, x, k : m # Ack(l, q, x, k)
    BY <1>2, RefusalHarmless DEF Harmless
  <2>. QED  BY <1>2, <2>1, <2>2, QuietGoes, NothingSent, RefusalHarmless
<1>. QED  BY <1>1, <1>2

LEMMA RequestVoteGoes ==
  ASSUME NEW L, NEW ns, NEW nt, NEW el, NEW inh, NEW com, NEW ap,
         Holds(L, ns, nt, el, inh, com, ap), NEW p \in Server, NEW e \in nt,
         e.tag = "RequestVote", NEW r, r = Step(ns[p], e)
  PROVE  Goes(ns, nt, el, inh, com, ap, p, r)
<1>. DEFINE s == ns[p]
            u == UpdateTerm(s, e.term)
            grant == /\ e.term = u.currentTerm
                     /\ u.votedFor = Nil \/ u.votedFor = e.candidateId
                     /\ Buggy \/ UpToDate(e.lastLogTerm, e.lastLogIndex, u.log)
            m(b) == [tag |-> "RequestVoteResponse", to |-> e.candidateId, from |-> s.me,
                     term |-> u.currentTerm, voteGranted |-> b]
            n == [u EXCEPT !.votedFor = e.candidateId]
<1>0. /\ ns \in [Server -> Node] /\ s \in Node /\ s.me = p /\ e \in Message
      /\ e.term \in Term /\ e.candidateId \in Server /\ L \in [Term -> Seq(Entry)]
  BY HoldsTypes, MessageTypes
<1>1. r = IF grant THEN Send(n, m(TRUE))
          ELSE IF e.term < u.currentTerm THEN Send(u, m(FALSE)) ELSE Quiet(u)
  BY DEF Step
<1>2. u \in Node /\ u.me = p /\ u.currentTerm \in Term
  BY <1>0, UpdateIs, NodeTypes
<1>3. Holds(L, [ns EXCEPT ![p] = u], nt, el, inh, com, ap)
  BY <1>0, TermTaken
<1>4. \A b \in BOOLEAN : m(b) \in Message
  BY <1>0, <1>2 DEF Message
<1>5. u.state = "Leader" => s.state = "Leader"
  BY <1>0, UpdateIs
<1>. HIDE DEF u
<1>6. CASE ~ grant
  <2>1. Refuses(p, u.currentTerm, m(FALSE))
    BY <1>4 DEF Refuses
  <2>. QED  BY <1>0, <1>1, <1>3, <1>5, <1>6, <2>1, RefusalGoes
<1>7. CASE grant
  <2>. DEFINE ms == [ns EXCEPT ![p] = u]
              g == GrantMsg(p, e.candidateId, e.term)
              xs == [ns EXCEPT ![p] = n]
  <2>1. ms[p] = u /\ [ms EXCEPT ![p] = n] = xs /\ xs[p] = n
    BY <1>0, OverwriteTwice
  <2>2. m(TRUE) = g /\ r.node = n /\ r.out = <<g>>
    <3>1. e.term = u.currentTerm /\ r = Send(n, m(TRUE))
      BY <1>1, <1>7
    <3>2. m(TRUE) = g
      BY <1>0, <3>1 DEF GrantMsg
    <3>. HIDE DEF m, n, g
    <3>. QED  BY <3>1, <3>2 DEF Send
  <2>3. Holds(L, xs, nt \cup {g}, el, inh, com, ap)
    <3>1. /\ ms[p].votedFor = Nil \/ ms[p].votedFor = e.candidateId
          /\ UpToDate(e.lastLogTerm, e.lastLogIndex, ms[p].log) /\ e.term = ms[p].currentTerm
      BY <1>7, <2>1, Constants
    <3>2. Holds(L, [ms EXCEPT ![p] = [ms[p] EXCEPT !.votedFor = e.candidateId]], nt \cup {g},
                el, inh, com, ap)
      BY <1>3, <3>1, VoteGranted
    <3>. QED  BY <2>1, <3>2
  <2>4. n.state = u.state
    BY <1>2 DEF Node
  <2>5. \A l, q, t, k : g # Ack(l, q, t, k)
    BY DEF GrantMsg, Ack
  <2>. HIDE DEF xs, g, n
  <2>6. Holds(L, xs, nt \cup {g} \cup {}, el, inh, com \cup NewlyCommitted(xs[p], nt, <<g>>),
              ap \cup NewlyApplied(s, xs[p]))
    <3>1. \A l, q \in Server, k \in Index, j \in 1..Len(<<g>>) :
            <<g>>[j] = Ack(l, q, xs[p].currentTerm, k)
              => Ack(l, q, xs[p].currentTerm, k) \in nt \cup {g}
      BY <2>5
    <3>2. nt \subseteq nt \cup {g} /\ \A x \in {} : Harmless(L, xs, el,
                                                com \cup NewlyCommitted(xs[p], nt, <<g>>), x)
      OBVIOUS
    <3>. QED  BY <1>0, <2>3, <3>1, <3>2, QuietEnds
  <2>7. nt \cup {g} \cup {} = nt \cup Range(r.out)
    BY <2>2, NothingSent
  <2>. QED  BY <1>0, <1>5, <2>1, <2>2, <2>4, <2>6, <2>7 DEF Goes, Ends, Elected, Inherited, xs
<1>. QED  BY <1>6, <1>7
=============================================================================
