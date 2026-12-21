--------------------------- MODULE SynodInvariant ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of SynodCluster: what holds of every priest,    *)
(* every vote and every message in every reachable state, and is enough to *)
(* show that each step keeps it. Its Rocq proof is generated from it, for  *)
(* every number of priests and every largest ballot and decree.            *)
(***************************************************************************)
EXTENDS SynodCluster

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ Buggy = FALSE

\* The configurations put it in the place of Voting's Ballot, which is Nat.
FiniteBallot == 0..MaxBallot

\* Priest q promised ballot b and reported <<vb, vd>> as his latest vote
\* below b, vb being NoBallot if he had cast none.
Promise(q, b, vb, vd) ==
  /\ nodes[q].nextBal >= b
  /\ vb < b
  /\ vb # NoBallot => <<vb, vd>> \in votes[q]
  /\ \A vt \in votes[q] : vt[1] < b => vt[1] <= vb

\* A majority's promises and votes show that no decree but d can be chosen
\* in a ballot below b.
Safe(b, d) == \E Q \in SUBSET Priest : IsMajority(Q) /\ V!ShowsSafeAt(Q, b, d)

\* A priest's ledger agrees with the votes he cast.
LedgerInv ==
  \A p \in Priest :
    /\ nodes[p].me = p
    /\ nodes[p].prevBal # NoBallot =>
         <<nodes[p].prevBal, nodes[p].prevDec>> \in votes[p]
    /\ \A vt \in votes[p] : vt[1] <= nodes[p].prevBal
    /\ nodes[p].lastTried # NoBallot => Owner(nodes[p].lastTried) = p

\* What the slip of paper of a priest who conducts a ballot records.
SlipInv ==
  \A p \in Priest :
    /\ nodes[p].status # "idle" =>
         /\ nodes[p].lastTried # NoBallot
         /\ \A q \in Priest : nodes[p].prevVotes[q].got =>
              Promise(q, nodes[p].lastTried, nodes[p].prevVotes[q].bal,
                      nodes[p].prevVotes[q].dec)
    /\ nodes[p].status = "polling" =>
         /\ nodes[p].decree # NoDecree
         /\ IsMajority(nodes[p].quorum)
         /\ Safe(nodes[p].lastTried, nodes[p].decree)
         /\ \A q \in nodes[p].voters :
              <<nodes[p].lastTried, nodes[p].decree>> \in votes[q]

\* What a message in the network says still holds.
PromiseInv == \A m \in net : m.tag = "LastVote" => Promise(m.pst, m.b, m.vbal, m.vdec)

BeginInv ==
  \A m \in net : m.tag = "BeginBallot" =>
    /\ Safe(m.b, m.d)
    /\ nodes[Owner(m.b)].lastTried >= m.b
    /\ nodes[Owner(m.b)].lastTried = m.b =>
         /\ nodes[Owner(m.b)].status # "trying"
         /\ nodes[Owner(m.b)].status = "polling" => nodes[Owner(m.b)].decree = m.d
    /\ \A n \in net : n.tag = "BeginBallot" /\ n.b = m.b => n.d = m.d

VotedInv ==
  /\ \A m \in net : m.tag = "Voted" => \E d \in Decree : <<m.b, d>> \in votes[m.pst]
  /\ \A q \in Priest : \A vt \in votes[q] :
       \E m \in net : m.tag = "BeginBallot" /\ m.b = vt[1] /\ m.d = vt[2]

\* A written or announced outcome is chosen.
OutcomeInv ==
  /\ OutcomeChosen
  /\ \A m \in net : m.tag = "Success" => m.d \in V!chosen

SynodInv == /\ TypeOK
            /\ LedgerInv
            /\ SlipInv
            /\ PromiseInv
            /\ BeginInv
            /\ VotedInv
            /\ OutcomeInv
=============================================================================
