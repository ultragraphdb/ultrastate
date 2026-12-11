-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import Paxos.Synod

/-! Tests of the Synod's priest node: the checks accept it, a scripted run
of the basic protocol among three priests chooses one decree, and the
deliberate bug records a vote the correct node refuses. -/

namespace PaxosTest.SynodTest

open UltrastateGraph.Core
open UltrastateGraph.Chart
open Paxos.Synod

/-! ### Values -/

/-- An integer of a domain, held as a `u8`. -/
def u (x : Int) : Val := .int x .u8

/-- Some integer of a domain. -/
def just (x : Int) : Val := .opt (some (u x))

/-- No value: −∞ or BLANK. -/
def blank : Val := .opt none

/-- An array of booleans. -/
def bools (bs : List Bool) : Val := .arr (bs.map .bool)

/-- A vote received in a `LastVote` message. -/
def vote (bal dec : Val) : Val := .opt (some (.record "Vote" [bal, dec]))

def tryNewBallot (b : Int) : Val := .variant "TryNewBallot" [u b]
def sendNextBallot (to : Int) : Val := .variant "SendNextBallot" [u to]
def nextBallot (b : Int) : Val := .variant "NextBallot" [u b]
def sendLastVote : Val := .variant "SendLastVote" []
def lastVote (b pst : Int) : Val := .variant "LastVote" [u b, u pst, blank, blank]
def startPolling (q : List Bool) (d : Int) : Val := .variant "StartPolling" [bools q, u d]
def sendBeginBallot (to : Int) : Val := .variant "SendBeginBallot" [u to]
def beginBallot (b d : Int) : Val := .variant "BeginBallot" [u b, u d]
def sendVoted : Val := .variant "SendVoted" []
def succeed : Val := .variant "Succeed" []
def sendSuccess (to : Int) : Val := .variant "SendSuccess" [u to]
def success (d : Int) : Val := .variant "Success" [u d]
def forget : Val := .variant "Forget" []

/-- The field `f` of a priest's state. -/
def field (s : Val) (f : String) : Option Val :=
  match s, (synod 3).record? "Node" with
  | .record _ vs, some d => ((d.fields.map (·.1)).zip vs).lookup f
  | _, _ => none

/-! ### The checks -/

#guard (synod 3).checks
#guard (machine 3).checks
-- Every size of the family, as a program and as a machine.
#guard family.checks
#guard family.size.values.all fun n => (machine n).checks
-- Each function names the section it implements.
#guard (synod 3).fns.all (·.ref.isSome)
-- One signal for each action of A1, and Forget.
#guard (machine 3).signals == ["TryNewBallot", "SendNextBallot", "NextBallot", "SendLastVote", "LastVote",
  "StartPolling", "SendBeginBallot", "BeginBallot", "SendVoted", "Voted", "Succeed", "SendSuccess", "Success",
  "Forget"]
-- The ledger is durable; the slip is not.
#guard ((synod 3).record? "Node").map (·.durable) ==
  some ["me", "outcome", "lastTried", "prevBal", "prevDec", "nextBal"]
#guard (buggyMachine 3).checks

/-! ### A cluster simulated by hand

Each priest is a node of its own; a message a step emits is delivered by
stepping its destination on the event of the same name, which carries the
message's fields but its destination. -/

/-- The priests' configurations and states, and what the last step did: its
outputs, the label of the transition that handled it, and a fault. -/
structure World where
  nodes : List (Config × Val)
  out : List Val := []
  label : Option String := none
  fault : Option Fault := none

/-- `n` priests, each started from its initial state. -/
def World.start (m : Machine) (n : Nat) : World :=
  { nodes := (List.range n).filterMap fun (p : Nat) => (m.start (initial n (p : Int))).toOption }

/-- Priest `p` steps on `ev`. -/
def World.on (m : Machine) (w : World) (p : Nat) (ev : Val) : World :=
  match w.fault, w.nodes[p]? with
  | none, some (cfg, s) =>
    match m.step cfg s ev with
    | .ok (t, cfg', s', out) => { w with nodes := w.nodes.set p (cfg', s'), out, label := t.map Tran.label }
    | .error f => { w with fault := some f }
  | none, none => { w with fault := some (.type_ "World.on" s!"no priest {p}") }
  | some _, _ => w

/-- The destination of a message and the event it is there. -/
def receipt : Val → Option (Nat × Val)
  | .variant name (.int to _ :: fields) => some (to.toNat, .variant name fields)
  | _ => none

/-- The last step's outputs delivered in order, each to its destination. -/
def World.deliver (m : Machine) (w : World) : World :=
  w.out.foldl (init := { w with out := [] }) fun w msg =>
    match receipt msg with
    | some (p, ev) => w.on m p ev
    | none => { w with fault := some (.type_ "World.deliver" "an output that is no message") }

/-- Priest `p` steps on `ev`, and what it emits is delivered. -/
def World.send (m : Machine) (w : World) (p : Nat) (ev : Val) : World :=
  (w.on m p ev).deliver m

/-- The field `f` of priest `p`. -/
def World.get (w : World) (p : Nat) (f : String) : Option Val :=
  w.nodes[p]?.bind fun (_, s) => field s f

/-- The leaf of priest `p`. -/
def World.leaf (w : World) (p : Nat) : Option String :=
  w.nodes[p]?.map (·.1.leaf)

/-! ### The basic protocol among three priests -/

def m : Machine := machine 3

def w0 : World := World.start m 3
#guard w0.nodes.map (·.1.leaf) == ["idle", "idle", "idle"]
#guard w0.get 1 "me" == some (u 1)

-- A message whose action is not enabled changes nothing: an idle priest
-- receives a `LastVote`, and cannot send a `NextBallot`.
#guard (w0.on m 2 (lastVote 0 1)).label == some "node.LastVote"
#guard (w0.on m 2 (lastVote 0 1)).nodes == w0.nodes
#guard (w0.on m 2 (sendNextBallot 1)).out == []

-- Priest 0 tries ballot 0, which he owns; ballot 1 is priest 1's.
#guard (w0.on m 0 (tryNewBallot 1)).label == some "node.TryNewBallot[else]"
def w1 : World := w0.on m 0 (tryNewBallot 0)
#guard w1.label == some "node.TryNewBallot[newBallotOk]"
#guard w1.leaf 0 == some "trying" && w1.get 0 "lastTried" == some (just 0)

-- He sends `NextBallot(0)` to himself and priest 1, who promise it.
#guard (w1.on m 0 (sendNextBallot 1)).out == [.variant "NextBallot" [u 1, u 0]]
def w2 : World := (w1.send m 0 (sendNextBallot 0)).send m 0 (sendNextBallot 1)
#guard w2.get 0 "nextBal" == some (just 0) && w2.get 1 "nextBal" == some (just 0)
#guard w2.get 2 "nextBal" == some blank

-- Each answers with a `LastVote` to the ballot's owner, priest 0: neither
-- has voted. Priest 2, who promised nothing, cannot send one.
#guard (w2.on m 1 sendLastVote).out == [.variant "LastVote" [u 0, u 0, u 1, blank, blank]]
#guard (w2.on m 2 sendLastVote).label == some "node.SendLastVote[else]"
def w3 : World := (w2.send m 0 sendLastVote).send m 1 sendLastVote
#guard w3.get 0 "prevVotes" == some (.arr [vote blank blank, vote blank blank, blank])

-- A quorum of one priest is no majority; a quorum with priest 2, who sent
-- no vote, is refused; priests 0 and 1 poll for decree 1.
#guard (w3.on m 0 (startPolling [true, false, false] 1)).label == some "trying.StartPolling[else]"
#guard (w3.on m 0 (startPolling [true, false, true] 1)).leaf 0 == some "trying"
def w4 : World := w3.on m 0 (startPolling [true, true, false] 1)
#guard w4.label == some "trying.StartPolling[majority]" && w4.leaf 0 == some "polling"
#guard w4.get 0 "decree" == some (just 1) && w4.get 0 "quorum" == some (bools [true, true, false])

-- `BeginBallot(0, 1)` goes to the quorum only; both vote.
#guard (w4.on m 0 (sendBeginBallot 2)).out == []
def w5 : World := (w4.send m 0 (sendBeginBallot 0)).send m 0 (sendBeginBallot 1)
#guard w5.get 1 "prevBal" == some (just 0) && w5.get 1 "prevDec" == some (just 1)
#guard w5.get 0 "prevBal" == some (just 0)

-- Their `Voted` messages reach priest 0; he succeeds only once both have.
#guard (w5.on m 1 sendVoted).out == [.variant "Voted" [u 0, u 0, u 1]]
#guard ((w5.send m 0 sendVoted).on m 0 succeed).label == some "polling.Succeed[else]"
def w6 : World := (w5.send m 0 sendVoted).send m 1 sendVoted
#guard w6.get 0 "voters" == some (bools [true, true, false])
def w7 : World := w6.on m 0 succeed
#guard w7.label == some "polling.Succeed[succeedOk]" && w7.get 0 "outcome" == some (just 1)

-- `Success(1)` makes priest 2's outcome priest 0's.
def w8 : World := w7.send m 0 (sendSuccess 2)
#guard w8.get 2 "outcome" == some (just 1) && w8.get 2 "outcome" == w8.get 0 "outcome"
#guard w8.fault.isNone
-- A written outcome is never overwritten.
#guard (w8.on m 2 (success 2)).label == some "node.Success[else]"
#guard (w8.on m 2 (success 2)).get 2 "outcome" == some (just 1)

-- A later ballot of priest 1 polls for the decree of the greatest vote it
-- hears of, 1, whatever decree its event offers.
def v1 : World := w8.on m 1 (tryNewBallot 1)
def v2 : World := (v1.send m 1 (sendNextBallot 1)).send m 1 (sendNextBallot 2)
def v3 : World := (v2.send m 1 sendLastVote).send m 2 sendLastVote
#guard v3.get 1 "prevVotes" == some (.arr [blank, vote (just 0) (just 1), vote blank blank])
def v4 : World := v3.on m 1 (startPolling [false, true, true] 2)
#guard v4.leaf 1 == some "polling" && v4.get 1 "decree" == some (just 1)

-- Forget loses the slip and keeps the ledger.
def f1 : World := v4.on m 1 forget
#guard f1.leaf 1 == some "idle"
#guard f1.get 1 "quorum" == some (bools [false, false, false]) && f1.get 1 "decree" == some blank
#guard f1.get 1 "prevVotes" == some (.arr [blank, blank, blank])
#guard f1.get 1 "lastTried" == some (just 1) && f1.get 1 "prevBal" == some (just 0)

/-! ### Ballots past the bound

Priest 0 owns ballots 0, 3 and 6 of 0 to 7. Past 6 he has none to try: a
Try New Ballot is an outcome of its own that changes nothing. -/

def b1 : World := w0.on m 0 (tryNewBallot 6)
#guard b1.get 0 "lastTried" == some (just 6)
#guard (b1.on m 0 (tryNewBallot 7)).label == some "node.TryNewBallot[ballotsExhausted]"
#guard (b1.on m 0 (tryNewBallot 7)).nodes == b1.nodes
-- Below the bound, a ballot not above `lastTried` is no new ballot.
#guard (w1.on m 0 (tryNewBallot 0)).label == some "node.TryNewBallot[else]"
#guard (w1.on m 0 (tryNewBallot 3)).label == some "node.TryNewBallot[newBallotOk]"

/-! ### The deliberate bug

Priest 1 promises ballot 0, then ballot 3, then receives the late
`BeginBallot(0, 2)`. The correct node refuses to vote in a ballot below
`nextBal`; the buggy one records the vote. -/

/-- Priest 1's late `BeginBallot` on the machine `m`. -/
def stale (m : Machine) : World :=
  (((World.start m 3).on m 1 (nextBallot 0)).on m 1 (nextBallot 3)).on m 1 (beginBallot 0 2)

#guard (stale (machine 3)).label == some "node.BeginBallot[else]"
#guard (stale (machine 3)).get 1 "prevBal" == some blank
#guard (stale (buggyMachine 3)).label == some "node.BeginBallot[beginBallotOk]"
#guard (stale (buggyMachine 3)).get 1 "prevBal" == some (just 0)
#guard (stale (buggyMachine 3)).get 1 "prevDec" == some (just 2)
#guard (stale (buggyMachine 3)).get 1 "nextBal" == some (just 3)

end PaxosTest.SynodTest
