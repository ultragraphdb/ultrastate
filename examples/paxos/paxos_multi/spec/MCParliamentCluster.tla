------------------------ MODULE MCParliamentCluster -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* The model ParliamentCluster is checked in. MCBallot replaces Voting's   *)
(* Ballot (Nat) so that Voting's quantifiers range over a finite set.      *)
(* MCNodeOut replaces NodeOut, which no behaviour reads: tla-rs evaluates  *)
(* a constant definition when it loads the model, and BSeq(Message, N)    *)
(* has more elements than memory holds.                                   *)
(***************************************************************************)
EXTENDS ParliamentCluster

MCBallot == 0..MaxBallot

MCNodeOut == {}

\* Each decree number runs an instance of Lamport's Voting: a legislator's
\* nextBal is its maxBal, and his votes for that number are its votes. The
\* model has decree numbers 0 and 1, one instance each.
V0 == INSTANCE Voting WITH Value <- Decree, Acceptor <- Legislator,
        Quorum <- Quorum, votes <- VotesAt(0),
        maxBal <- [p \in Legislator |-> nodes[p].nextBal]
V1 == INSTANCE Voting WITH Value <- Decree, Acceptor <- Legislator,
        Quorum <- Quorum, votes <- VotesAt(1),
        maxBal <- [p \in Legislator |-> nodes[p].nextBal]

\* The refinement of each instance.
VotingSpec0 == V0!Spec
VotingSpec1 == V1!Spec

\* Voting's invariant of each instance. Voting's theorem
\* VotesSafeImpliesConsistency: at most one decree is then chosen.
VotingInv0 == V0!Inv
VotingInv1 == V1!Inv
=============================================================================
