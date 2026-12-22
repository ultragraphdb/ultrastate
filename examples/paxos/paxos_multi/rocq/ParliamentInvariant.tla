------------------------ MODULE ParliamentInvariant -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The inductive invariant of ParliamentCluster: what holds of every       *)
(* legislator, every vote and every message in every reachable state, and  *)
(* is enough to show that each step keeps it. Most parts hold for each     *)
(* decree number k by itself. The Rocq text of its lemmas is generated     *)
(* from it, for every number of legislators and every largest ballot,      *)
(* decree and decree number.                                               *)
(***************************************************************************)
EXTENDS ParliamentCluster

ASSUME Constants == /\ N \in Nat \ {0}
                    /\ MaxBallot \in Nat
                    /\ MaxDecree \in Nat
                    /\ MaxNumber \in Nat
                    /\ Buggy = FALSE

\* The configurations put it in the place of NodeOut, which no behaviour
\* reads and whose sequences of messages are too many to list.
NoNodeOut == {}


\* Legislator q answers no ballot below b any more, and <<vb, vd>> is the
\* last vote he cast for number k below b, or vb is NoBallot and he cast none.
Promise(k, q, b, vb, vd) ==
  /\ nodes[q].nextBal >= b
  /\ vb < b
  /\ vb # NoBallot => <<vb, vd>> \in votes[q][k]
  /\ \A vt \in votes[q][k] : vt[1] < b => vt[1] <= vb

\* The same of a set Q of legislators: v is the last vote among theirs.
Covers(k, Q, b, v) ==
  /\ v.bal < b
  /\ v.bal = NoBallot => v.dec = NoDecree
  /\ v.bal # NoBallot => \E q \in Q : <<v.bal, v.dec>> \in votes[q][k]
  /\ \A q \in Q : \A vt \in votes[q][k] : vt[1] < b => vt[1] <= v.bal

\* The votes of Q show that no decree but d is or will be chosen for number k
\* below ballot b: Voting's ShowsSafeAt, for number k.
Shows(k, Q, b, d) ==
  /\ \A a \in Q : nodes[a].nextBal >= b
  /\ \E c \in -1..(b - 1) :
       /\ (c # -1) => \E a \in Q : <<c, d>> \in votes[a][k]
       /\ \A x \in (c + 1)..(b - 1), a \in Q : \A w \in Decree : <<x, w>> \notin votes[a][k]

Safe(k, b, d) == \E Q \in Quorum : Shows(k, Q, b, d)

\* A legislator's ledger: his last vote for each number, and his own ballot.
LedgerInv ==
  \A p \in Legislator :
    /\ nodes[p].me = p
    /\ nodes[p].lastTried # NoBallot => Owner(nodes[p].lastTried) = p
    /\ \A k \in Number :
         /\ nodes[p].prevBal[k] <= nodes[p].nextBal
         /\ nodes[p].prevBal[k] # NoBallot =>
              <<nodes[p].prevBal[k], nodes[p].prevDec[k]>> \in votes[p][k]
         /\ \A vt \in votes[p][k] : vt[1] <= nodes[p].prevBal[k]
         /\ nodes[p].prevBal[k] = NoBallot => nodes[p].prevDec[k] = NoDecree

\* A president's slip of paper, for each decree number k. What the reports he
\* holds promise, while his ledger leaves k open:
Held(p) ==
  nodes[p].status # "idle" =>
    /\ nodes[p].lastTried # NoBallot
    /\ \A q \in nodes[p].senders : nodes[q].nextBal >= nodes[p].lastTried
    /\ \A k \in Number : nodes[p].outcome[k] = NoDecree =>
         Covers(k, nodes[p].senders, nodes[p].lastTried, nodes[p].maxVote[k])

\* Nothing is proposed before a quorum reported:
Waits(p) ==
  nodes[p].status = "trying" =>
    \A k \in Number : nodes[p].decree[k] = NoDecree /\ nodes[p].voters[k] = {}

\* What he proposed is safe, and who he counts voted for it:
Polls(p) ==
  nodes[p].status = "polling" =>
    /\ IsMajority(nodes[p].quorum)
    /\ nodes[p].quorum = nodes[p].senders
    /\ \A k \in Number :
         /\ nodes[p].decree[k] # NoDecree => Safe(k, nodes[p].lastTried, nodes[p].decree[k])
         /\ \A q \in nodes[p].voters[k] :
              <<nodes[p].lastTried, nodes[p].decree[k]>> \in votes[q][k]

SlipInv == \A p \in Legislator : Held(p) /\ Waits(p) /\ Polls(p)

\* While a president polls a new important decree under number k, the votes
\* his quorum cast at or above k are none below his ballot.
FreshInv ==
  \A p \in Legislator, k \in Number :
    (/\ nodes[p].status = "polling"
     /\ IsImportant(nodes[p].decree[k])
     /\ nodes[p].maxVote[k].dec = NoDecree)
      => \A i \in Number : i >= k =>
           \A q \in nodes[p].quorum : \A vt \in votes[q][i] : vt[1] >= nodes[p].lastTried

\* The ledger of a ballot's president holds every decree up to the n he sent.
PrefixInv ==
  \A m \in net : m.tag = "NextBallot" =>
    \A k \in Number : k <= m.n => nodes[Owner(m.b)].outcome[k] # NoDecree

\* A LastVote reports for number k a chosen decree or the last vote, unless
\* the president's ledger holds a decree for k.
ReportInv ==
  \A m \in net : m.tag = "LastVote" =>
    /\ nodes[m.pst].nextBal >= m.b
    /\ \A k \in Number :
         \/ m.known[k] # NoDecree
         \/ nodes[Owner(m.b)].outcome[k] # NoDecree
         \/ /\ Promise(k, m.pst, m.b, m.vote[k].bal, m.vote[k].dec)
            /\ m.vote[k].bal = NoBallot => m.vote[k].dec = NoDecree

BeginInv ==
  \A m \in net : m.tag = "BeginBallot" =>
    /\ Safe(m.num, m.b, m.d)
    /\ nodes[Owner(m.b)].lastTried >= m.b
    /\ nodes[Owner(m.b)].lastTried = m.b =>
         /\ nodes[Owner(m.b)].status # "trying"
         /\ nodes[Owner(m.b)].status = "polling" => nodes[Owner(m.b)].decree[m.num] = m.d
    /\ \A n \in net : n.tag = "BeginBallot" /\ n.b = m.b /\ n.num = m.num => n.d = m.d

VotedInv ==
  /\ \A m \in net : m.tag = "Voted" =>
       \E d \in Decree : <<m.b, d>> \in votes[m.pst][m.num]
  /\ \A q \in Legislator, k \in Number : \A vt \in votes[q][k] :
       \E m \in net : m.tag = "BeginBallot" /\ m.num = k /\ m.b = vt[1] /\ m.d = vt[2]

\* Every written or reported decree is chosen.
OutcomeInv ==
  /\ OutcomeChosen
  /\ \A m \in net : m.tag = "Success" => m.d \in Chosen(m.num)
  /\ \A m \in net : m.tag = "LastVote" =>
       \A k \in Number : m.known[k] # NoDecree => m.known[k] \in Chosen(k)

ParliamentInv ==
  /\ TypeOK
  /\ LedgerInv
  /\ SlipInv
  /\ FreshInv
  /\ PrefixInv
  /\ ReportInv
  /\ BeginInv
  /\ VotedInv
  /\ OutcomeInv
=============================================================================
