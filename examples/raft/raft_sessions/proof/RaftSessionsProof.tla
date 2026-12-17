-------------------------- MODULE RaftSessionsProof --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The claims of RaftSessionsCluster hold in every state, for every number *)
(* of servers and clients and every largest serial number and log length.  *)
(***************************************************************************)
EXTENDS RaftSessionsConstants, TLAPS

\* Entry i of log a is newer than all before it of the same client.
New(a, i) == \A j \in 1..(i - 1) : a[j].client = a[i].client => a[j].serial < a[i].serial

\* Table t is that of the first k entries of log a, and each of them that is
\* new took effect, as d records.
Gives(a, d, k, t) ==
  /\ k <= Len(a)
  /\ \A i \in 1..k : a[i].serial <= t[a[i].client] /\ (New(a, i) => i \in d)
  /\ \A c \in Client : t[c] = 0 \/ \E i \in 1..k : New(a, i) /\ a[i].client = c /\ a[i].serial =
       t[c]

Agreement ==
  /\ \A p \in Server : Gives(log, ran, nodes[p].at, nodes[p].last)
  /\ \A m \in net : Gives(log, ran, m.at, m.last)
  /\ \A i \in ran : i <= Len(log) /\ New(log, i)
  /\ \A i \in skipped :
       /\ i <= Len(log) /\ ~ New(log, i)
       /\ \E j \in ran : j < i /\ log[j].client = log[i].client /\ log[j].serial >= log[i].serial

Inv == /\ TypeOK
       /\ \A p \in Server : nodes[p].me = p
       /\ agreed => Agreement

LEMMA RangeIs ==
  Range(<<>>) = {} /\ \A x : Range(<<x>>) = {x}
BY DEF Range

LEMMA BSeqIs ==
  ASSUME NEW T, NEW n \in Nat, NEW a
  PROVE  a \in BSeq(T, n) <=> a \in Seq(T) /\ Len(a) <= n
BY DEF BSeq

LEMMA LogTypes ==
  ASSUME NEW a \in BSeq(Command, MaxIndex)
  PROVE  /\ a \in Seq(Command) /\ Len(a) \in Nat /\ Len(a) <= MaxIndex
         /\ \A i \in 1..Len(a) : a[i] \in Command /\ a[i].client \in Client /\ a[i].serial \in Nat
                                 /\ a[i].serial >= 1
BY BSeqIs, Constants DEF Command, Serial

LEMMA InvInit == Init => Inv
<1>. SUFFICES ASSUME Init PROVE Inv
  OBVIOUS
<1>1. \A p \in Server : InitNode(p) \in Node
  BY Constants DEF InitNode, Node, Index, Table
<1>2. <<>> \in BSeq(Command, MaxIndex)
  BY BSeqIs, Constants
<1>3. TypeOK
  BY <1>1, <1>2 DEF Init, TypeOK
<1>4. Agreement
  BY Constants DEF Init, Agreement, InitNode, Gives
<1>. QED  BY <1>3, <1>4 DEF Init, Inv, InitNode

\* A longer log keeps what its beginning gave.
LEMMA GivesOn ==
  ASSUME NEW a \in Seq(Command), NEW b \in Seq(Command), NEW d, NEW f, d \subseteq f,
         Len(a) <= Len(b), \A i \in 1..Len(a) : b[i] = a[i],
         NEW k \in Nat, NEW t, Gives(a, d, k, t)
  PROVE  Gives(b, f, k, t)
<1>1. \A i \in 1..Len(a) : New(b, i) <=> New(a, i)
  BY DEF New
<1>. QED  BY <1>1 DEF Gives

LEMMA InvNext == Inv /\ [Next]_vars => Inv'
<1>1. CASE UNCHANGED vars
  BY <1>1 DEF vars, Inv, TypeOK, Agreement, Gives, New
<1>2. ASSUME Inv, Next PROVE Inv'
  <2>a. PICK p \in Server : \E e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <1>2 DEF Next
  <2>1. PICK e : (e \in LocalEvent \/ (e \in net /\ e.to = p)) /\ Take(p, e)
    BY <2>a
  <2>. DEFINE s == nodes[p]
              r == Step(s, e)
  <2>2. /\ s \in Node /\ s.me = p /\ nodes \in [Server -> Node] /\ net \subseteq Message
        /\ log \in BSeq(Command, MaxIndex) /\ ran \subseteq 1..MaxIndex /\
             skipped \subseteq 1..MaxIndex
        /\ agreed \in BOOLEAN /\ (e \in LocalEvent \/ (e \in Message /\ e \in net))
        /\ s.at \in Nat /\ s.at <= MaxIndex /\ s.last \in Table
    BY <1>2, <2>1, Constants DEF Inv, TypeOK, Node, Index
  <2>3. /\ nodes' = [nodes EXCEPT ![p] = r.node]
        /\ net' = net \cup Range(r.out)
    BY <2>1 DEF Take
  <2>4. /\ log \in Seq(Command) /\ Len(log) \in Nat /\ Len(log) <= MaxIndex
        /\ \A i \in 1..Len(log) : log[i] \in Command /\ log[i].client \in Client
                                  /\ log[i].serial \in Nat /\ log[i].serial >= 1
    BY <2>2, LogTypes
  \* An event that applies no entry: look at the server and what it sends.
  <2>5. ASSUME r.node \in Node, r.node.me = p,
               log' = log, ran' = ran, skipped' = skipped, agreed' = agreed,
               \A m \in Range(r.out) : m \in Message,
               agreed => Gives(log, ran, r.node.at, r.node.last),
               agreed => \A m \in Range(r.out) : Gives(log, ran, m.at, m.last)
        PROVE  Inv'
    <3>. HIDE DEF r
    <3>1. TypeOK'
      BY <2>2, <2>3, <2>5 DEF TypeOK
    <3>2. \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
      BY <2>2, <2>3
    <3>3. (\A q \in Server : nodes[q].me = q)'
      BY <1>2, <2>5, <3>2 DEF Inv
    <3>4. ASSUME agreed PROVE Agreement'
      <4>1. Agreement
        BY <1>2, <3>4 DEF Inv
      <4>2. \A q \in Server : Gives(log, ran, nodes'[q].at, nodes'[q].last)
        BY <2>5, <3>2, <3>4, <4>1 DEF Agreement
      <4>3. \A m \in net' : Gives(log, ran, m.at, m.last)
        BY <2>3, <2>5, <3>4, <4>1 DEF Agreement
      <4>. QED  BY <2>5, <4>1, <4>2, <4>3 DEF Agreement
    <3>. QED  BY <2>5, <3>1, <3>3, <3>4 DEF Inv
  <2>6. agreed => Gives(log, ran, s.at, s.last)
    BY <1>2 DEF Inv, Agreement
  <2>7. CASE e.tag = "Apply"
    <3>. DEFINE x == [client |-> e.client, serial |-> e.serial]
                k == s.at + 1
                old == e.serial > s.last[e.client]
    <3>1. /\ e.client \in Client /\ e.serial \in Nat /\ e.serial >= 1 /\ e.serial <= MaxSerial
          /\ x \in Command /\ s.last[e.client] \in Nat /\ s.last[e.client] <= MaxSerial
      BY <2>1, <2>2, <2>7, Constants DEF LocalEvent, Message, Command, Serial, Table
    <3>2. /\ log' = IF s.at = Len(log) /\ Len(log) < MaxIndex THEN Append(log, x) ELSE log
          /\ ran' = IF r.node.at > s.at /\ r.node.run THEN ran \cup {r.node.at} ELSE ran
          /\ skipped' = IF r.node.at > s.at /\ ~ r.node.run THEN skipped \cup
               {r.node.at} ELSE skipped
          /\ agreed' = (agreed /\ (s.at < Len(log) => log[s.at + 1] = x))
      BY <2>1, <2>7 DEF Take
    <3>3. CASE s.at = MaxIndex
      <4>1. r.node = s /\ r.out = <<>>
        BY <2>7, <3>3 DEF Step, Quiet
      <4>2. log' = log /\ ran' = ran /\ skipped' = skipped
        BY <2>2, <2>4, <3>2, <3>3, <4>1
      <4>3. (agreed' => agreed) /\ agreed' \in BOOLEAN
        BY <2>2, <3>2
      <4>4. nodes' = nodes /\ net' = net
        BY <2>2, <2>3, <4>1, RangeIs
      <4>. QED  BY <1>2, <4>2, <4>3, <4>4 DEF Inv, TypeOK, Agreement, Gives, New
    <3>4. CASE s.at # MaxIndex
      <4>1. /\ r.out = <<>> /\ r.node \in Node /\ r.node.me = p /\ r.node.at = k /\ r.node.run = old
            /\ r.node.last = IF old THEN [s.last EXCEPT ![e.client] = e.serial] ELSE s.last
        <5>1. r.out = <<>> /\ r.node = IF old THEN [s EXCEPT !.at = @ + 1, !.last[e.client] =
                e.serial, !.run = TRUE]
                                       ELSE [s EXCEPT !.at = @ + 1, !.run = FALSE]
          BY <2>7, <3>4 DEF Step, Quiet
        <5>2. k \in Index /\ e.serial \in 0..MaxSerial
          BY <2>2, <3>1, <3>4, Constants DEF Index
        <5>. HIDE DEF r
        <5>. QED  BY <2>2, <3>1, <5>1, <5>2 DEF Node, Table
      <4>. HIDE DEF r
      <4>2. k \in 1..MaxIndex /\ k \in Nat /\ r.node.at > s.at
        BY <2>2, <3>4, <4>1, Constants
      <4>3. /\ ran' = IF old THEN ran \cup {k} ELSE ran
            /\ skipped' = IF old THEN skipped ELSE skipped \cup {k}
        BY <3>2, <4>1, <4>2
      <4>4. log' \in BSeq(Command, MaxIndex)
        BY <2>2, <2>4, <3>1, <3>2, BSeqIs, Constants
      <4>5. TypeOK'
        BY <2>2, <2>3, <3>2, <4>1, <4>2, <4>3, <4>4, RangeIs DEF TypeOK
      <4>6. \A q \in Server : nodes'[q] = IF q = p THEN r.node ELSE nodes[q]
        BY <2>2, <2>3
      <4>7. (\A q \in Server : nodes[q].me = q)'
        BY <1>2, <4>1, <4>6 DEF Inv
      <4>8. ASSUME agreed' PROVE Agreement'
        <5>1. Agreement /\ agreed /\ (s.at < Len(log) => log[k] = x)
          BY <1>2, <3>2, <4>8 DEF Inv
        <5>2. s.at <= Len(log)
          BY <5>1 DEF Agreement, Gives
        <5>3. /\ log' \in Seq(Command) /\ Len(log') \in Nat /\ Len(log) <= Len(log') /\
                   k <= Len(log')
              /\ log'[k] = x /\ \A i \in 1..Len(log) : log'[i] = log[i]
              /\ Len(log') <= MaxIndex
          BY <2>2, <2>4, <3>1, <3>2, <3>4, <4>4, <5>1, <5>2, LogTypes
        <5>4. \A i \in 1..Len(log) : New(log', i) <=> New(log, i)
          BY <2>4, <5>3 DEF New
        <5>5. ran \subseteq ran' /\ skipped \subseteq skipped'
          BY <4>3
        <5>6. \A i \in Nat : \A t : Gives(log, ran, i, t) => Gives(log', ran', i, t)
          BY <2>4, <5>3, <5>5, GivesOn
        <5>7. Gives(log, ran, s.at, s.last)
          BY <5>1 DEF Agreement
        <5>8. New(log', k) <=> old
          <6>1. \A j \in 1..s.at : log'[j] = log[j] /\ log[j].serial <= s.last[log[j].client]
            BY <2>2, <2>4, <5>2, <5>3, <5>7 DEF Gives
          <6>2. ASSUME old PROVE New(log', k)
            BY <2>2, <2>4, <3>1, <5>2, <5>3, <6>1, <6>2 DEF New
          <6>3. ASSUME ~ old PROVE ~ New(log', k)
            <7>1. PICK i \in 1..s.at : log[i].client = e.client /\ log[i].serial = s.last[e.client]
              BY <3>1, <5>7, <6>3 DEF Gives
            <7>. QED  BY <2>2, <2>4, <3>1, <5>2, <5>3, <6>1, <6>3, <7>1 DEF New
          <6>. QED  BY <6>2, <6>3
        <5>9. Gives(log', ran', k, r.node.last)
          <6>1. \A i \in 1..k : log'[i].serial <= r.node.last[log'[i].client]
                                /\ (New(log', i) => i \in ran')
            <7>. TAKE i \in 1..k
            <7>1. CASE i = k
              BY <2>2, <3>1, <4>1, <4>3, <5>3, <5>8, <7>1 DEF Table
            <7>2. CASE i # k
              <8>1. /\ i \in 1..s.at /\ i \in 1..Len(log) /\ log'[i] = log[i]
                    /\ log[i].serial <= s.last[log[i].client] /\ (New(log, i) => i \in ran)
                    /\ log[i].client \in Client /\ log[i].serial \in Nat
                BY <2>2, <2>4, <5>2, <5>3, <5>7, <7>2 DEF Gives
              <8>2. s.last[log[i].client] \in Nat /\
                      s.last[log[i].client] <= r.node.last[log[i].client]
                BY <2>2, <3>1, <4>1, <8>1, Constants DEF Table
              <8>3. r.node.last[log[i].client] \in Nat
                BY <2>2, <3>1, <4>1, <8>1, Constants DEF Table
              <8>. QED  BY <5>4, <5>5, <8>1, <8>2, <8>3
            <7>. QED  BY <7>1, <7>2
          <6>2. ASSUME NEW c \in Client, r.node.last[c] # 0
                PROVE  \E i \in 1..k : New(log', i) /\ log'[i].client = c
                                       /\ log'[i].serial = r.node.last[c]
            <7>1. CASE old /\ c = e.client
              BY <2>2, <3>1, <4>1, <4>2, <5>3, <5>8, <7>1 DEF Table
            <7>2. CASE ~ (old /\ c = e.client)
              <8>1. r.node.last[c] = s.last[c]
                BY <2>2, <4>1, <7>2 DEF Table
              <8>2. PICK i \in 1..s.at : New(log, i) /\ log[i].client = c /\ log[i].serial =
                           s.last[c]
                BY <5>7, <6>2, <8>1 DEF Gives
              <8>3. i \in 1..k /\ i \in 1..Len(log)
                BY <2>2, <2>4, <5>2
              <8>. QED  BY <5>3, <5>4, <8>1, <8>2, <8>3
            <7>. QED  BY <7>1, <7>2
          <6>. QED  BY <5>3, <6>1, <6>2 DEF Gives
        <5>10. \A q \in Server : Gives(log', ran', nodes'[q].at, nodes'[q].last)
          <6>1. \A q \in Server : nodes[q].at \in Nat /\ Gives(log, ran, nodes[q].at, nodes[q].last)
            BY <2>2, <5>1, Constants DEF Agreement, Node, Index
          <6>. QED  BY <4>1, <4>6, <5>6, <5>9, <6>1
        <5>11. \A m \in net' : Gives(log', ran', m.at, m.last)
          <6>1. net' = net
            BY <2>3, <4>1, RangeIs
          <6>2. \A m \in net : m.at \in Nat
            BY <2>2, Constants DEF Message, Index
          <6>3. \A m \in net : Gives(log, ran, m.at, m.last)
            BY <5>1 DEF Agreement
          <6>. QED  BY <5>6, <6>1, <6>2, <6>3
        <5>12. \A i \in ran' : i <= Len(log') /\ New(log', i)
          <6>1. \A i \in ran : i \in 1..Len(log) /\ New(log, i)
            BY <2>2, <2>4, <5>1 DEF Agreement
          <6>. QED  BY <2>4, <4>3, <5>3, <5>4, <5>8, <6>1
        <5>13. \A i \in skipped' :
                 /\ i <= Len(log') /\ ~ New(log', i)
                 /\ \E j \in ran' : j < i /\ log'[j].client = log'[i].client
                                    /\ log'[j].serial >= log'[i].serial
          <6>. TAKE i \in skipped'
          <6>1. CASE i \in skipped
            <7>1. /\ i \in 1..Len(log) /\ ~ New(log, i)
                  /\ \E j \in ran : j < i /\ log[j].client = log[i].client /\
                       log[j].serial >= log[i].serial
              BY <2>2, <2>4, <5>1, <6>1 DEF Agreement
            <7>2. PICK j \in ran : j < i /\ log[j].client = log[i].client /\
                         log[j].serial >= log[i].serial
              BY <7>1
            <7>3. j \in 1..Len(log)
              BY <2>2, <2>4, <7>1, <7>2
            <7>. QED  BY <2>4, <5>3, <5>4, <5>5, <7>1, <7>2, <7>3
          <6>2. CASE i \notin skipped
            <7>1. i = k /\ ~ old
              BY <4>3, <6>2
            <7>2. PICK j \in 1..s.at : New(log, j) /\ log[j].client = e.client /\ log[j].serial =
                         s.last[e.client]
              BY <3>1, <5>7, <7>1 DEF Gives
            <7>3. j \in ran /\ j \in 1..Len(log) /\ j < k
              BY <2>2, <2>4, <5>2, <5>7, <7>2 DEF Gives
            <7>. QED  BY <3>1, <5>3, <5>5, <5>8, <7>1, <7>2, <7>3
          <6>. QED  BY <6>1, <6>2
        <5>. QED  BY <5>10, <5>11, <5>12, <5>13 DEF Agreement
      <4>. QED  BY <4>5, <4>7, <4>8 DEF Inv
    <3>. QED  BY <3>3, <3>4
  <2>8. CASE e.tag = "Ship"
    <3>. DEFINE m == [tag |-> "Snapshot", to |-> e.to, at |-> s.at, last |-> s.last]
    <3>1. /\ log' = log /\ ran' = ran /\ skipped' = skipped /\ agreed' = agreed /\ e.to \in Server
          /\ r.node = s /\ (r.out = <<>> \/ r.out = <<m>>)
      BY <2>1, <2>2, <2>8 DEF Take, Step, Quiet, Send, LocalEvent, Message
    <3>2. m \in Message /\ m.at = s.at /\ m.last = s.last
      BY <2>2, <3>1 DEF Message, Node
    <3>. HIDE DEF r, m
    <3>. QED  BY <2>2, <2>5, <2>6, <3>1, <3>2, RangeIs
  <2>9. CASE e.tag = "Snapshot"
    <3>a. /\ log' = log /\ skipped' = skipped /\ agreed' = agreed
          /\ ran' = IF r.node.at > s.at /\ r.node.run THEN ran \cup {r.node.at} ELSE ran
      BY <2>1, <2>9 DEF Take
    <3>b. /\ e \in net /\ e.at \in Index /\ e.last \in Table /\ r.out = <<>>
          /\ r.node = s \/ r.node = [s EXCEPT !.at = e.at, !.last = e.last, !.run = FALSE]
      BY <2>1, <2>2, <2>9, Constants DEF Step, Quiet, LocalEvent, Message
    <3>c. ~ (r.node.at > s.at /\ r.node.run)
      <4>. HIDE DEF r
      <4>. QED  BY <2>2, <3>b DEF Node
    <3>1. /\ log' = log /\ ran' = ran /\ skipped' = skipped /\ agreed' = agreed
          /\ e \in net /\ e.at \in Index /\ e.last \in Table /\ r.out = <<>>
          /\ r.node = s \/ r.node = [s EXCEPT !.at = e.at, !.last = e.last, !.run = FALSE]
      BY <3>a, <3>b, <3>c
    <3>2. agreed => Gives(log, ran, e.at, e.last)
      BY <1>2, <3>1 DEF Inv, Agreement
    <3>. HIDE DEF r
    <3>. QED  BY <2>2, <2>5, <2>6, <3>1, <3>2, RangeIs DEF Node
  <2>10. CASE e.tag = "Restart"
    <3>a. /\ log' = log /\ skipped' = skipped /\ agreed' = agreed
          /\ ran' = IF r.node.at > s.at /\ r.node.run THEN ran \cup {r.node.at} ELSE ran
      BY <2>1, <2>10 DEF Take
    <3>b. r.out = <<>> /\ r.node = InitNode(p) /\ ~ InitNode(p).run
      BY <2>2, <2>10 DEF Step, Quiet, InitNode
    <3>1. /\ log' = log /\ ran' = ran /\ skipped' = skipped /\ agreed' = agreed
          /\ r.out = <<>> /\ r.node = InitNode(p)
      <4>. HIDE DEF r
      <4>. QED  BY <3>a, <3>b
    <3>2. InitNode(p) \in Node /\ InitNode(p).me = p /\
            Gives(log, ran, InitNode(p).at, InitNode(p).last)
      BY <2>2, <2>4, Constants DEF InitNode, Node, Index, Table, Gives
    <3>. HIDE DEF r
    <3>. QED  BY <2>5, <3>1, <3>2, RangeIs
  <2>. QED  BY <2>2, <2>7, <2>8, <2>9, <2>10 DEF LocalEvent, Message
<1>. QED  BY <1>1, <1>2

THEOREM InvariantHolds == Spec => []Inv
BY InvInit, InvNext, PTL DEF Spec

THEOREM TypesHold == Spec => []TypeOK
BY InvariantHolds, PTL DEF Inv

-----------------------------------------------------------------------------
LEMMA InvRunsOnce == Inv => RunsOnce
<1>. SUFFICES ASSUME Inv, agreed, NEW i \in ran, NEW j \in ran, log[i] = log[j]
              PROVE  i = j
  BY DEF RunsOnce
<1>1. /\ i \in Nat /\ j \in Nat /\ i >= 1 /\ j >= 1 /\ i <= Len(log) /\ j <= Len(log)
      /\ New(log, i) /\ New(log, j) /\ log[i].serial \in Nat
  BY LogTypes, Constants DEF Inv, TypeOK, Agreement
<1>. QED  BY <1>1 DEF New

LEMMA InvSameEffect == Inv => SameEffect
BY DEF Inv, Agreement, SameEffect

LEMMA InvNothingLost == Inv => NothingLost
BY DEF Inv, Agreement, NothingLost

THEOREM CommandsRunOnce == Spec => []RunsOnce
BY InvariantHolds, InvRunsOnce, PTL

THEOREM ServersDecideAlike == Spec => []SameEffect
BY InvariantHolds, InvSameEffect, PTL

THEOREM OnlyOldCommandsAreSkipped == Spec => []NothingLost
BY InvariantHolds, InvNothingLost, PTL
=============================================================================
