-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph

/-!
A priest of the Synod's basic protocol (*The Part-Time Parliament*,
appendix A1, with A2's Forget) as a `Core` program and its chart.

The state holds the priest's ledger, kept across a crash (`durable`), and
his slip of paper; the slip's `status` is the chart's state: `idle`,
`trying` or `polling`, each below `node`. Every action of A1 is an event:
a Receive action's event carries the message, a local action's event
carries the choices the paper leaves free (a ballot, a quorum, a decree, a
destination). A guard holds when the paper's action is enabled; an event
whose action is not enabled changes nothing. A Send action emits its message
with its destination. The history variable 𝓑 belongs to the cluster, not
to a priest.

`examples/paxos/paper/README.md` lists every departure from the paper.
-/

namespace Paxos.Synod

open UltrastateGraph.Core
open UltrastateGraph.Chart

/-- The largest ballot number, unless `synod` is given another. -/
def maxBallot : Int := 7

/-- The priest node of a Synod of `n` priests whose ballots run from 0 to
`top`. -/
def synod (n : Int) (top : Int := maxBallot) : Prog := core! {
  domain Priest := 0 ..= n - 1
  domain Ballot := 0 ..= top
  domain Decree := 0 ..= 2
  -- A vote a `LastVote` message reported: its ballot and decree, none if
  -- the priest never voted.
  record Vote { bal : Option Ballot, dec : Option Decree }
  record Node {
    durable me : Priest,
    durable outcome : Option Decree,
    durable lastTried : Option Ballot,
    durable prevBal : Option Ballot,
    durable prevDec : Option Decree,
    durable nextBal : Option Ballot,
    prevVotes : [Option Vote; n.toNat],
    quorum : [bool; n.toNat],
    voters : [bool; n.toNat],
    decree : Option Decree,
  }
  enum Event {
    TryNewBallot { b : Ballot },
    SendNextBallot { to : Priest },
    NextBallot { b : Ballot },
    SendLastVote,
    LastVote { b : Ballot, pst : Priest, vbal : Option Ballot, vdec : Option Decree },
    StartPolling { q : [bool; n.toNat], d : Decree },
    SendBeginBallot { to : Priest },
    BeginBallot { b : Ballot, d : Decree },
    SendVoted,
    Voted { b : Ballot, pst : Priest },
    Succeed,
    SendSuccess { to : Priest },
    Success { d : Decree },
    Forget,
  }
  enum Message {
    NextBallot { to : Priest, b : Ballot },
    LastVote { to : Priest, b : Ballot, pst : Priest, vbal : Option Ballot, vdec : Option Decree },
    BeginBallot { to : Priest, b : Ballot, d : Decree },
    Voted { to : Priest, b : Ballot, pst : Priest },
    Success { to : Priest, d : Decree },
  }
  state Node
  event Event
  output Message
  outbox 1
  #[ref = "Paxos A1, owner(b)"]
  reads owner(b : Ballot) -> Priest { b % (n : u8) }
  -- `b` above `x`, `None` standing for −∞.
  #[ref = "Paxos A1, the ledger"]
  reads above(b : Ballot, x : Option Ballot) -> bool {
    match x { Some(y) => b > y, None => true }
  }
  #[ref = "Paxos A1, the ledger"]
  reads atLeast(b : Ballot, x : Option Ballot) -> bool {
    match x { Some(y) => b >= y, None => true }
  }
  #[ref = "Paxos A1, the ledger"]
  reads isBal(b : Ballot, x : Option Ballot) -> bool {
    match x { Some(y) => b == y, None => false }
  }
  #[ref = "Paxos A1, Try New Ballot"]
  reads newBallotOk() -> bool {
    match event {
      TryNewBallot(b) => above(b, state.lastTried) && owner(b) == state.me,
      _ => false
    }
  }
  -- No ballot this priest owns lies above `lastTried` within the bound.
  #[ref = "Paxos A1, Try New Ballot"]
  reads ballotsExhausted() -> bool {
    let mut any : bool := false
    for x in Ballot {
      if above(x, state.lastTried) && owner(x) == state.me { any := true }
    }
    !any
  }
  #[ref = "Paxos A1, Try New Ballot"]
  action tryNewBallot() {
    match event {
      TryNewBallot(b) => {
        state.lastTried := Some(b)
        state.prevVotes := [None::<Vote>; n.toNat]
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Send NextBallot Message"]
  action sendNextBallot() {
    match event {
      SendNextBallot(to) => {
        match state.lastTried { Some(b) => emit Message::NextBallot { to: to, b: b }, None => { } }
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Receive NextBallot(b) Message"]
  reads nextBallotOk() -> bool {
    match event { NextBallot(b) => atLeast(b, state.nextBal), _ => false }
  }
  #[ref = "Paxos A1, Receive NextBallot(b) Message"]
  action receiveNextBallot() {
    match event { NextBallot(b) => state.nextBal := Some(b), _ => { } }
  }
  #[ref = "Paxos A1, Send LastVote Message"]
  reads lastVoteEnabled() -> bool {
    match state.nextBal { Some(b) => above(b, state.prevBal), None => false }
  }
  #[ref = "Paxos A1, Send LastVote Message"]
  action sendLastVote() {
    match state.nextBal {
      Some(b) => emit Message::LastVote {
        to: owner(b), b: b, pst: state.me, vbal: state.prevBal, vdec: state.prevDec
      }
      None => { }
    }
  }
  #[ref = "Paxos A1, Receive LastVote(b, v) Message"]
  reads lastVoteMatches() -> bool {
    match event { LastVote(b) => isBal(b, state.lastTried), _ => false }
  }
  #[ref = "Paxos A1, Receive LastVote(b, v) Message"]
  action receiveLastVote() {
    match event {
      LastVote(b, p, vb, vd) => state.prevVotes[p] := Some(Vote { bal: vb, dec: vd })
      _ => { }
    }
  }
  -- More than half of the priests are in `q`.
  #[ref = "Paxos A1, Start Polling Majority Set Q"]
  reads isMajority(q : [bool; n.toNat]) -> bool {
    let mut c : u8 := 0u8
    for p in Priest {
      if q[p] { c := c + 1u8 }
    }
    c > (n / 2 : u8)
  }
  -- Every priest in `q` sent a vote for the current ballot.
  #[ref = "Paxos A1, Start Polling Majority Set Q"]
  reads fromSenders(q : [bool; n.toNat]) -> bool {
    let mut ok : bool := true
    for p in Priest {
      if q[p] {
        match state.prevVotes[p] { Some => { }, None => ok := false }
      }
    }
    ok
  }
  #[ref = "Paxos A1, Start Polling Majority Set Q"]
  reads majority() -> bool {
    match event { StartPolling(q) => isMajority(q) && fromSenders(q), _ => false }
  }
  -- The decree of the vote in `prevVotes` with the greatest ballot, the
  -- first priest's among equal ballots; none if no vote has a ballot.
  #[ref = "Paxos A1, Start Polling Majority Set Q"]
  reads maxVoteDec() -> Option Decree {
    let mut bal : Option Ballot := None::<Ballot>
    let mut dec : Option Decree := None::<Decree>
    for p in Priest {
      match state.prevVotes[p] {
        Some(v) => {
          match v.bal {
            Some(x) => { if above(x, bal) { bal := Some(x); dec := v.dec } }
            None => { }
          }
        }
        None => { }
      }
    }
    dec
  }
  -- The decree is the greatest vote's, or the event's if no vote has one.
  #[ref = "Paxos A1, Start Polling Majority Set Q"]
  action startPolling() {
    match event {
      StartPolling(q, d) => {
        state.quorum := q
        state.voters := [false; n.toNat]
        match maxVoteDec() {
          Some(x) => state.decree := Some(x)
          None => state.decree := Some(d)
        }
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Send BeginBallot Message"]
  reads inQuorum() -> bool {
    match event { SendBeginBallot(to) => state.quorum[to], _ => false }
  }
  #[ref = "Paxos A1, Send BeginBallot Message"]
  action sendBeginBallot() {
    match event {
      SendBeginBallot(to) => {
        match state.lastTried {
          Some(b) => {
            match state.decree { Some(d) => emit Message::BeginBallot { to: to, b: b, d: d }, None => { } }
          }
          None => { }
        }
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Receive BeginBallot(b, d) Message"]
  reads beginBallotOk() -> bool {
    match event {
      BeginBallot(b) => isBal(b, state.nextBal) && above(b, state.prevBal),
      _ => false
    }
  }
  #[ref = "Paxos A1, Receive BeginBallot(b, d) Message"]
  action receiveBeginBallot() {
    match event {
      BeginBallot(b, d) => {
        state.prevBal := Some(b)
        state.prevDec := Some(d)
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Send Voted Message"]
  reads hasVoted() -> bool {
    match state.prevBal { Some => true, None => false }
  }
  #[ref = "Paxos A1, Send Voted Message"]
  action sendVoted() {
    match state.prevBal {
      Some(b) => emit Message::Voted { to: owner(b), b: b, pst: state.me }
      None => { }
    }
  }
  #[ref = "Paxos A1, Receive Voted(b, q) Message"]
  reads votedMatches() -> bool {
    match event { Voted(b) => isBal(b, state.lastTried), _ => false }
  }
  #[ref = "Paxos A1, Receive Voted(b, q) Message"]
  action receiveVoted() {
    match event { Voted(b, p) => state.voters[p] := true, _ => { } }
  }
  -- Every priest of the quorum voted.
  #[ref = "Paxos A1, Succeed"]
  reads quorumVoted() -> bool {
    let mut ok : bool := true
    for p in Priest {
      if state.quorum[p] && !state.voters[p] { ok := false }
    }
    ok
  }
  #[ref = "Paxos A1, Succeed"]
  reads succeedOk() -> bool {
    match state.outcome { Some => false, None => quorumVoted() }
  }
  #[ref = "Paxos A1, Succeed"]
  action succeed() {
    match state.decree { Some(d) => state.outcome := Some(d), None => { } }
  }
  #[ref = "Paxos A1, Send Success Message"]
  reads hasOutcome() -> bool {
    match state.outcome { Some => true, None => false }
  }
  #[ref = "Paxos A1, Send Success Message"]
  action sendSuccess() {
    match event {
      SendSuccess(to) => {
        match state.outcome { Some(d) => emit Message::Success { to: to, d: d }, None => { } }
      }
      _ => { }
    }
  }
  #[ref = "Paxos A1, Receive Success(d) Message"]
  reads noOutcome() -> bool {
    match state.outcome { Some => false, None => true }
  }
  #[ref = "Paxos A1, Receive Success(d) Message"]
  action receiveSuccess() {
    match event { Success(d) => state.outcome := Some(d), _ => { } }
  }
  -- The slip of paper lost: every field of it back to its initial value.
  #[ref = "Paxos A2, Forget"]
  action forget() {
    state.prevVotes := [None::<Vote>; n.toNat]
    state.quorum := [false; n.toNat]
    state.voters := [false; n.toNat]
    state.decree := None::<Decree>
  }
}

/-- The priest's chart. `node` handles the actions enabled in every status;
`trying` and `polling` those the paper enables in that status alone, which
`node` leaves unchanged elsewhere. -/
def chart : Chart := chart! {
  machine Synod;
  initial -> node;
  state node {
    initial -> idle;
    TryNewBallot {
      [newBallotOk] -> trying / tryNewBallot;
      [ballotsExhausted];
      [else];
    }
    NextBallot { [nextBallotOk] / receiveNextBallot; [else]; }
    SendLastVote { [lastVoteEnabled] / sendLastVote; [else]; }
    BeginBallot { [beginBallotOk] / receiveBeginBallot; [else]; }
    SendVoted { [hasVoted] / sendVoted; [else]; }
    SendSuccess { [hasOutcome] / sendSuccess; [else]; }
    Success { [noOutcome] / receiveSuccess; [else]; }
    Forget -> idle / forget;
    SendNextBallot;
    LastVote;
    StartPolling;
    SendBeginBallot;
    Voted;
    Succeed;
  }
  state idle : node { }
  state trying : node {
    SendNextBallot / sendNextBallot;
    LastVote { [lastVoteMatches] / receiveLastVote; [else]; }
    StartPolling { [majority] -> polling / startPolling; [else]; }
  }
  state polling : node {
    SendBeginBallot { [inQuorum] / sendBeginBallot; [else]; }
    Voted { [votedMatches] / receiveVoted; [else]; }
    Succeed { [succeedOk] / succeed; [else]; }
  }
}

/-- The priest node of a Synod of `n` priests: its program and its chart. -/
def machine (n : Int) (top : Int := maxBallot) : Machine :=
  { prog := synod n top, chart }

/-- The Synod's node for every number of priests from 1 to 7. -/
def family : Family where
  size := { name := "Priests", lo := 1, hi := 7 }
  prog n := synod n

/-- The state of priest `me` of `n` before any action: an empty ledger and
a blank slip. Every integer is held as a `u8`, the representation of each
domain for every size of `family`. -/
def initial (n me : Int) : Val :=
  .record "Node" [.int me .u8, .opt none, .opt none, .opt none, .opt none, .opt none,
    .arr (List.replicate n.toNat (.opt none)), .arr (List.replicate n.toNat (.bool false)),
    .arr (List.replicate n.toNat (.bool false)), .opt none]

/-! ### The deliberate bug

A priest who votes in a ballot numbered below `nextBal`, the ballot he last
promised to join: his `beginBallotOk` asks only that the ballot lie above
his last vote. -/

/-- The guard of the deliberate bug. -/
def buggyBeginBallotOk : Fn where
  name := "beginBallotOk"
  result := some (.bool, .match_ .event [
    .mk "BeginBallot" ["b"] (.call "above" [.var "b", .field .state "prevBal"]),
    .mk "_" [] (.bool false)])
  ref := some "Paxos A1, Receive BeginBallot(b, d) Message"

/-- `synod` with the deliberate bug in place of `beginBallotOk`. -/
def buggy (n : Int) (top : Int := maxBallot) : Prog :=
  let p := synod n top
  { p with fns := p.fns.map fun f => if f.name == "beginBallotOk" then buggyBeginBallotOk else f }

/-- The machine of `buggy`. -/
def buggyMachine (n : Int) (top : Int := maxBallot) : Machine :=
  { prog := buggy n top, chart }

end Paxos.Synod
