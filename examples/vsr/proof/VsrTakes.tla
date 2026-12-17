------------------------------ MODULE VsrTakes ------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* Every event of Step, taken by any replica, keeps the invariant.         *)
(***************************************************************************)
EXTENDS VsrViewChange

LEMMA StepGoes ==
  ASSUME NEW L, NEW B, NEW ns, NEW nt, NEW com, Holds(L, B, ns, nt, com),
         NEW p \in Replica, NEW e, e \in LocalEvent \/ (e \in nt /\ e.to = p)
  PROVE  Goes(ns, nt, com, p, Step(ns[p], e))
<1>. DEFINE s == ns[p]
<1>1. /\ s \in Node /\ s.me = p /\ s.view \in View /\ s.view \in Nat /\ s.status \in Status
      /\ IsPrimary(s) = (Primary(s.view) = p) /\ nt \subseteq Message
      /\ Active(s) = (s.status # "recovering") /\ s.log \in Log
  BY HoldsTypes, NodeTypes, Constants DEF IsPrimary, Active
<1>2. Goes(ns, nt, com, p, Quiet(s))
  BY NothingGoes
<1>3. /\ e \in LocalEvent => e.tag \in {"ClientRequest", "Timeout", "SendCommit",
                                        "SendDoViewChange", "Crash"}
      /\ (e \in LocalEvent /\ e.tag = "ClientRequest") => e.op \in Op
      /\ e \in nt => e \in Message /\ e.tag \in {"Prepare", "PrepareOk", "Commit",
                       "StartViewChange", "DoViewChange", "StartView", "Recovery",
                       "RecoveryResponse"}
  BY <1>1, MessageTypes DEF LocalEvent
<1>. HIDE DEF Holds, Goes, s
<1>4. CASE e \in LocalEvent
  <2>1. CASE e.tag = "ClientRequest"
    <3>1. CASE s.status = "normal" /\ IsPrimary(s) /\ Len(s.log) < MaxLog
      <4>1. Step(s, e) = [node |-> [s EXCEPT !.log = Append(s.log, e.op)],
                          out |-> [t \in 1..(N - 1) |->
                                     [tag |-> "Prepare", to |-> Peer(p, t), v |-> s.view,
                                      op |-> e.op, n |-> Len(s.log) + 1, k |-> s.commit]]]
        BY <1>1, <2>1, <3>1 DEF Step, Node
      <4>. QED  BY <1>1, <1>3, <1>4, <2>1, <3>1, <4>1, RequestGoes DEF s
    <3>2. CASE ~ (s.status = "normal" /\ IsPrimary(s) /\ Len(s.log) < MaxLog)
      <4>1. Step(s, e) = Quiet(s)
        BY <2>1, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>2. CASE e.tag = "Timeout"
    <3>1. CASE /\ Active(s) /\ s.view < MaxView
               /\ (s.status = "viewChange" \/ ~ IsPrimary(s))
      <4>1. Step(s, e) = Join(s, s.view + 1, {})
        BY <2>2, <3>1 DEF Step
      <4>2. s.view + 1 \in View /\ s.view + 1 > s.view /\ {} \in SUBSET Replica
        BY <1>1, <3>1, Constants DEF View
      <4>3. Holds(L, B, [ns EXCEPT ![p] = Join(s, s.view + 1, {}).node],
                  nt \cup Range(Join(s, s.view + 1, {}).out), com)
        BY <1>1, <3>1, <4>2, JoinGoes DEF s
      <4>. QED  BY <4>1, <4>3, GoesBy DEF s
    <3>2. CASE ~ (/\ Active(s) /\ s.view < MaxView
                  /\ (s.status = "viewChange" \/ ~ IsPrimary(s)))
      <4>1. Step(s, e) = Quiet(s)
        BY <2>2, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>3. CASE e.tag = "SendCommit"
    <3>1. CASE s.status = "normal" /\ IsPrimary(s) /\ s.commit = Len(s.log)
      <4>1. Step(s, e) = [node |-> s,
                          out |-> [t \in 1..(N - 1) |->
                                     [tag |-> "Commit", to |-> Peer(p, t), v |-> s.view,
                                      k |-> s.commit]]]
        BY <1>1, <2>3, <3>1 DEF Step
      <4>. QED  BY <3>1, <4>1, SendCommitGoes DEF s
    <3>2. CASE ~ (s.status = "normal" /\ IsPrimary(s) /\ s.commit = Len(s.log))
      <4>1. Step(s, e) = Quiet(s)
        BY <2>3, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>4. CASE e.tag = "SendDoViewChange"
    <3>1. Step(s, e) = IF s.status = "viewChange" /\ Cardinality(s.svcFrom) >= F
                       THEN Send(s, DVC(s)) ELSE Quiet(s)
      BY <2>4 DEF Step
    <3>. QED  BY <1>2, <3>1, SendChangeGoes DEF s
  <2>5. CASE e.tag = "Crash"
    <3>1. CASE s.nonce < MaxNonce /\ FirstFaulty <= s.me /\ s.me <= LastFaulty
      <4>1. Step(s, e) = [node |-> [Settled(s) EXCEPT !.nonce = @ + 1, !.view = @,
                                      !.status = "recovering", !.log = <<>>,
                                      !.commit = 0, !.lastNormal = 0],
                          out |-> [t \in 1..(N - 1) |->
                                     [tag |-> "Recovery", to |-> Peer(p, t), i |-> p,
                                      x |-> s.nonce + 1]]]
        BY <1>1, <2>5, <3>1, Constants DEF Step
      <4>. QED  BY <3>1, <4>1, CrashGoes DEF s
    <3>2. CASE ~ (s.nonce < MaxNonce /\ FirstFaulty <= s.me /\ s.me <= LastFaulty)
      <4>1. Step(s, e) = Quiet(s)
        BY <2>5, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <1>3, <1>4, <2>1, <2>2, <2>3, <2>4, <2>5
<1>5. CASE e \in nt /\ e.to = p
  <2>1. CASE e.tag = "Prepare"
    <3>1. CASE s.status = "normal" /\ e.v = s.view /\ ~ IsPrimary(s) /\ e.n = Len(s.log) + 1
      <4>1. Step(s, e) = Send([s EXCEPT !.log = Append(s.log, e.op),
                                        !.commit = Max(s.commit, Min(e.k, e.n))],
                              Ok(p, s.view, e.n))
        BY <1>1, <2>1, <3>1 DEF Step, Ok
      <4>. QED  BY <1>1, <1>5, <2>1, <3>1, <4>1, PrepareGoes DEF s
    <3>2. CASE ~ (s.status = "normal" /\ e.v = s.view /\ ~ IsPrimary(s) /\ e.n = Len(s.log) + 1)
      <4>1. Step(s, e) = Quiet(s)
        BY <2>1, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>2. CASE e.tag = "PrepareOk"
    <3>1. CASE s.status = "normal" /\ e.v = s.view /\ IsPrimary(s) /\ e.n <= Len(s.log)
      <4>. DEFINE a == [s.acked EXCEPT ![e.i] = Max(s.acked[e.i], e.n)]
      <4>1. Step(s, e) = Quiet([s EXCEPT !.acked = a,
                                  !.commit = Max(s.commit, CommitPoint(p, a, Len(s.log)))])
        BY <1>1, <2>2, <3>1 DEF Step
      <4>. QED  BY <1>1, <1>5, <2>2, <3>1, <4>1, PrepareOkGoes DEF s
    <3>2. CASE ~ (s.status = "normal" /\ e.v = s.view /\ IsPrimary(s) /\ e.n <= Len(s.log))
      <4>1. Step(s, e) = Quiet(s)
        BY <2>2, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>3. CASE e.tag = "Commit"
    <3>1. Step(s, e) = IF s.status = "normal" /\ e.v = s.view /\ ~ IsPrimary(s)
                       THEN Quiet([s EXCEPT !.commit = Max(s.commit, Min(e.k, Len(s.log)))])
                       ELSE Quiet(s)
      BY <2>3 DEF Step
    <3>. QED  BY <1>2, <1>5, <2>3, <3>1, CommitGoes DEF s
  <2>4. CASE e.tag = "StartViewChange"
    <3>1. e.v \in View /\ e.v \in Nat /\ e.i \in Replica
      BY <1>1, <1>5, <2>4, MessageTypes, Numbers
    <3>2. CASE Active(s) /\ e.v > s.view
      <4>. ~ (e.v < s.view)
        BY <1>1, <3>1, <3>2
      <4>1. Step(s, e) = Join(s, e.v, {e.i})
        BY <2>4, <3>2 DEF Step
      <4>2. Holds(L, B, [ns EXCEPT ![p] = Join(s, e.v, {e.i}).node],
                  nt \cup Range(Join(s, e.v, {e.i}).out), com)
        BY <1>1, <3>1, <3>2, JoinGoes DEF s
      <4>. QED  BY <4>1, <4>2, GoesBy DEF s
    <3>3. CASE ~ (Active(s) /\ e.v > s.view)
      <4>1. \/ Step(s, e) = Quiet(s)
            \/ /\ s.status = "viewChange"
               /\ Step(s, e) = Quiet([s EXCEPT !.svcFrom = s.svcFrom \cup {e.i}])
        BY <2>4, <3>3 DEF Step
      <4>. QED  BY <1>2, <3>1, <4>1, AskedGoes DEF s
    <3>. QED  BY <3>2, <3>3
  <2>5. CASE e.tag = "DoViewChange"
    <3>1. e.v \in View /\ e.v \in Nat
      BY <1>5, <2>5, ChangeMessage
    <3>2. CASE \/ ~ Active(s) \/ Primary(e.v) # s.me \/ e.v < s.view
               \/ e.v = s.view /\ (s.status # "viewChange" \/ e.i \in s.dvcFrom)
      <4>1. Step(s, e) = Quiet(s)
        BY <2>5, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>3. CASE Active(s) /\ Primary(e.v) = s.me /\ e.v > s.view
      <4>1. Step(s, e) = [node |-> [Settled(s) EXCEPT !.view = e.v, !.status = "viewChange",
                                      !.dvcFrom = {e.i}, !.dvcLog = e.l,
                                      !.dvcNormal = e.vn, !.dvcCommit = e.k],
                          out |-> SVCs(p, e.v)]
        <5>1. ~ (e.v < s.view) /\ ~ (e.v = s.view)
          BY <1>1, <3>1, <3>3
        <5>. QED  BY <1>1, <2>5, <3>3, <5>1 DEF Step
      <4>. QED  BY <1>1, <1>5, <2>5, <3>3, <4>1, FirstChangeGoes DEF s
    <3>4. CASE /\ Active(s) /\ Primary(e.v) = s.me /\ e.v = s.view
               /\ s.status = "viewChange" /\ e.i \notin s.dvcFrom
      BY <1>1, <1>5, <2>5, <3>4, ChangeGoes DEF s
    <3>. QED  BY <1>1, <3>1, <3>2, <3>3, <3>4
  <2>6. CASE e.tag = "StartView"
    <3>1. CASE Active(s) /\ (e.v > s.view \/ (e.v = s.view /\ s.status = "viewChange"))
      BY <1>1, <1>5, <2>6, <3>1, StartGoes DEF s
    <3>2. CASE ~ (Active(s) /\ (e.v > s.view \/ (e.v = s.view /\ s.status = "viewChange")))
      <4>1. Step(s, e) = Quiet(s)
        BY <2>6, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>7. CASE e.tag = "Recovery"
    <3>. DEFINE a == [tag |-> "RecoveryResponse", to |-> e.i, v |-> s.view, x |-> e.x,
                      l |-> IF IsPrimary(s) THEN s.log ELSE <<>>,
                      k |-> IF IsPrimary(s) THEN s.commit ELSE NoCommit, j |-> p]
    <3>1. Step(s, e) = IF s.status = "normal" THEN Send(s, a) ELSE Quiet(s)
      BY <1>1, <2>7 DEF Step
    <3>. QED  BY <1>2, <1>5, <2>7, <3>1, RecoveryGoes DEF s
  <2>8. CASE e.tag = "RecoveryResponse"
    <3>1. CASE s.status = "recovering" /\ e.x = s.nonce /\ e.v >= s.view
      BY <1>5, <2>8, <3>1, ResponseGoes DEF s
    <3>2. CASE ~ (s.status = "recovering" /\ e.x = s.nonce /\ e.v >= s.view)
      <4>1. Step(s, e) = Quiet(s)
        BY <2>8, <3>2 DEF Step
      <4>. QED  BY <1>2, <4>1 DEF s
    <3>. QED  BY <3>1, <3>2
  <2>. QED  BY <1>3, <1>5, <2>1, <2>2, <2>3, <2>4, <2>5, <2>6, <2>7, <2>8
<1>. QED  BY <1>4, <1>5
=============================================================================
