-------------------------- MODULE MCSynodClusterB3 --------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* One behaviour of SynodCluster, with 3 priests and ballots 0-2, taken    *)
(* step by step from Script. It ends with priest 2 polling the quorum      *)
(* {0, 2} for decree 1, the decree of the greatest vote reported to him,   *)
(* priest 1's. The greatest vote of the quorum is priest 2's, for decree   *)
(* 0, so the state violates B3AsStated.                                    *)
(***************************************************************************)
EXTENDS SynodCluster

VARIABLE pc

\* A step of the script: priest p takes the event e, a local event or a
\* message in the network addressed to him.
Local(p, e) == [p |-> p, local |-> TRUE, e |-> e]
Receive(e) == [p |-> e.to, local |-> FALSE, e |-> e]

Try(b) == [tag |-> "TryNewBallot", b |-> b]
SendNext(to) == [tag |-> "SendNextBallot", to |-> to]
SendLast == [tag |-> "SendLastVote"]
Poll(q, d) == [tag |-> "StartPolling", q |-> q, d |-> d]
SendBegin(to) == [tag |-> "SendBeginBallot", to |-> to]
NextBallot(to, b) == [tag |-> "NextBallot", to |-> to, b |-> b]
LastVote(to, b, pst, vbal, vdec) ==
  [tag |-> "LastVote", to |-> to, b |-> b, pst |-> pst,
   vbal |-> vbal, vdec |-> vdec]
BeginBallot(to, b, d) == [tag |-> "BeginBallot", to |-> to, b |-> b, d |-> d]

Script == <<
  \* Ballot 0: priest 0 polls {0, 2} for decree 0, and priest 2 votes.
  Local(0, Try(0)), Local(0, SendNext(0)), Local(0, SendNext(2)),
  Receive(NextBallot(0, 0)), Receive(NextBallot(2, 0)),
  Local(0, SendLast), Local(2, SendLast),
  Receive(LastVote(0, 0, 0, NoBallot, NoDecree)),
  Receive(LastVote(0, 0, 2, NoBallot, NoDecree)),
  Local(0, Poll({0, 2}, 0)), Local(0, SendBegin(2)),
  Receive(BeginBallot(2, 0, 0)),
  \* Ballot 1: priest 1 polls {0, 1} for decree 1, and priest 1 votes.
  Local(1, Try(1)), Local(1, SendNext(0)), Local(1, SendNext(1)),
  Receive(NextBallot(0, 1)), Receive(NextBallot(1, 1)),
  Local(0, SendLast), Local(1, SendLast),
  Receive(LastVote(1, 1, 0, NoBallot, NoDecree)),
  Receive(LastVote(1, 1, 1, NoBallot, NoDecree)),
  Local(1, Poll({0, 1}, 1)), Local(1, SendBegin(1)),
  Receive(BeginBallot(1, 1, 1)),
  \* Ballot 2: all three priests report to priest 2, who polls {0, 2}.
  Local(2, Try(2)),
  Local(2, SendNext(0)), Local(2, SendNext(1)), Local(2, SendNext(2)),
  Receive(NextBallot(0, 2)), Receive(NextBallot(1, 2)),
  Receive(NextBallot(2, 2)),
  Local(0, SendLast), Local(1, SendLast), Local(2, SendLast),
  Receive(LastVote(2, 2, 0, NoBallot, NoDecree)),
  Receive(LastVote(2, 2, 1, 1, 1)), Receive(LastVote(2, 2, 2, 0, 0)),
  Local(2, Poll({0, 2}, 0)) >>

ScriptInit == Init /\ pc = 1

\* The script's next step, which is a step of Next.
ScriptNext ==
  /\ pc <= Len(Script)
  /\ LET s == Script[pc]
     IN  /\ IF s.local THEN s.e \in LocalEvent ELSE s.e \in net
         /\ Take(s.p, s.e)
  /\ pc' = pc + 1

\* B3 of section 2.1 for the ballot a priest polls, its quorum the set Q of
\* Start Polling: its decree is that of the greatest vote below the ballot
\* that a priest of the quorum cast.
B3AsStated ==
  \A p \in Priest : nodes[p].status = "polling" =>
    \A q \in nodes[p].quorum : \A v \in votes[q] :
      ( /\ v[1] < nodes[p].lastTried
        /\ \A r \in nodes[p].quorum : \A w \in votes[r] :
             w[1] < nodes[p].lastTried => w[1] <= v[1] )
      => nodes[p].decree = v[2]
=============================================================================
