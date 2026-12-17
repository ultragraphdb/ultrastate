----------------------------- MODULE RaftServer -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
(***************************************************************************)
(* A server of Raft (In Search of an Understandable Consensus Algorithm,   *)
(* extended version, Figure 2 and section 5), written in TLA-core.         *)
(*                                                                         *)
(* The server is a value of type Node. Step(s, e) is its step: from state  *)
(* s and event e, the next state and the messages it sends, at most one to *)
(* each other server. A received message is the event of the same shape;  *)
(* a timeout, a client's command and a restart are local events. An event  *)
(* whose rule does not apply changes nothing.                              *)
(*                                                                         *)
(* Nil (-1) stands for the paper's null. ../paper/README.md lists every    *)
(* departure from the paper.                                               *)
(***************************************************************************)
EXTENDS Integers, FiniteSets, Sequences, BoundedSeq

CONSTANTS N,         \* the number of servers
          MaxTerm,   \* the largest term
          MaxLog,    \* the largest log length
          MaxValue,  \* the largest command
          Buggy      \* TRUE: the deliberate bug, a vote for a stale log

Server == 0..(N - 1)
Term == 0..MaxTerm
Index == 0..MaxLog
Value == 0..MaxValue
Nil == -1
OptServer == Server \cup {Nil}
Role == {"Follower", "Candidate", "Leader"}

\* A log entry: the command and the term in which the leader received it.
Entry == [term : Term, val : Value]

Node == [me : Server,
         \* persistent state, kept across a crash
         currentTerm : Term, votedFor : OptServer, log : BSeq(Entry, MaxLog),
         \* volatile state, lost in a crash
         state : Role, commitIndex : Index, votesGranted : SUBSET Server,
         \* volatile state on leaders
         nextIndex : [Server -> 1..(MaxLog + 1)], matchIndex : [Server -> Index]]

Message ==
       [tag : {"RequestVote"}, to : Server, term : Term, candidateId : Server,
        lastLogIndex : Index, lastLogTerm : Term]
  \cup [tag : {"RequestVoteResponse"}, to : Server, from : Server, term : Term,
        voteGranted : BOOLEAN]
  \cup [tag : {"AppendEntries"}, to : Server, term : Term, leaderId : Server,
        prevLogIndex : Index, prevLogTerm : Term, entries : BSeq(Entry, 1),
        leaderCommit : Index]
  \cup [tag : {"AppendEntriesResponse"}, to : Server, from : Server, term : Term,
        success : BOOLEAN, matchIndex : Index]

LocalEvent ==
       [tag : {"Timeout", "Restart"}]
  \cup [tag : {"ClientRequest"}, v : Value]

Event == LocalEvent \cup Message

\* The step's result: the next state and the messages sent, one to each other
\* server at most.
NodeOut == [node : Node, out : BSeq(Message, N - 1)]

InitNode(p) ==
  [me |-> p, currentTerm |-> 0, votedFor |-> Nil, log |-> <<>>,
   state |-> "Follower", commitIndex |-> 0, votesGranted |-> {},
   nextIndex |-> [q \in Server |-> 1], matchIndex |-> [q \in Server |-> 0]]

IsMajority(q) == 2 * Cardinality(q) > N

\* The i-th server other than me, for i in 1..N - 1.
Other(me, i) == IF i <= me THEN i - 1 ELSE i

LastTerm(log) == IF log = <<>> THEN 0 ELSE log[Len(log)].term

\* A candidate's log, given by its last term and index, is at least as
\* up-to-date as log (section 5.4.1).
UpToDate(lastTerm, lastIndex, log) ==
  \/ lastTerm > LastTerm(log)
  \/ lastTerm = LastTerm(log) /\ lastIndex >= Len(log)

Quiet(s) == [node |-> s, out |-> <<>>]
Send(s, m) == [node |-> s, out |-> <<m>>]

\* A follower: the votes and the leader's state back to their initial values.
Follow(s) == [s EXCEPT !.state = "Follower", !.votesGranted = {},
                       !.nextIndex = [q \in Server |-> 1],
                       !.matchIndex = [q \in Server |-> 0]]

\* A term T > currentTerm in a request or response: set currentTerm = T,
\* convert to follower.
UpdateTerm(s, t) ==
  IF t > s.currentTerm
  THEN [Follow(s) EXCEPT !.currentTerm = t, !.votedFor = Nil]
  ELSE s

\* A candidate with votes from a majority becomes leader; nextIndex is the
\* leader's last log index + 1, matchIndex 0.
Promote(s) ==
  IF s.state = "Candidate" /\ IsMajority(s.votesGranted)
  THEN [s EXCEPT !.state = "Leader", !.votesGranted = {},
                 !.nextIndex = [q \in Server |-> Len(s.log) + 1],
                 !.matchIndex = [q \in Server |-> 0]]
  ELSE s

\* Index i lies above commitIndex, holds an entry of the current term, and a
\* majority holds it, the leader included.
CanCommit(s, i) ==
  /\ i > s.commitIndex
  /\ i <= Len(s.log)
  /\ s.log[i].term = s.currentTerm
  /\ IsMajority({s.me} \cup {q \in Server : s.matchIndex[q] >= i})

\* commitIndex becomes the greatest index CanCommit allows, if any.
AdvanceCommit(s) ==
  IF \E i \in Index : CanCommit(s, i)
  THEN [s EXCEPT !.commitIndex =
          CHOOSE i \in Index : CanCommit(s, i) /\ \A j \in Index : CanCommit(s, j) => j <= i]
  ELSE s

RequestVote(s, p) ==
  [tag |-> "RequestVote", to |-> p, term |-> s.currentTerm, candidateId |-> s.me,
   lastLogIndex |-> Len(s.log), lastLogTerm |-> LastTerm(s.log)]

\* AppendEntries to p: the entry at nextIndex[p], if the log holds one, and
\* commitIndex, but no more than the index of the request's last entry, the
\* most the receiver may use.
AppendEntries(s, p) ==
  LET prev == s.nextIndex[p] - 1
      last == IF prev < Len(s.log) THEN prev + 1 ELSE prev
  IN  [tag |-> "AppendEntries", to |-> p, term |-> s.currentTerm, leaderId |-> s.me,
       prevLogIndex |-> prev,
       prevLogTerm |-> IF prev >= 1 /\ prev <= Len(s.log) THEN s.log[prev].term ELSE 0,
       entries |-> IF prev < Len(s.log) THEN <<s.log[prev + 1]>> ELSE <<>>,
       leaderCommit |-> IF s.commitIndex < last THEN s.commitIndex ELSE last]

\* A leader sends AppendEntries to each other server in every step that
\* changes its state, so the network always holds those its state calls for.
Lead(s) ==
  IF s.state = "Leader"
  THEN [node |-> s, out |-> [i \in 1..(N - 1) |-> AppendEntries(s, Other(s.me, i))]]
  ELSE Quiet(s)

AppendEntriesResponse(s, leader, ok, match) ==
  [tag |-> "AppendEntriesResponse", to |-> leader, from |-> s.me,
   term |-> s.currentTerm, success |-> ok, matchIndex |-> match]

\* The log holds an entry at prev whose term is prevTerm, and the new entries
\* fit within MaxLog.
Matches(log, prev, prevTerm, entries) ==
  /\ prev + Len(entries) <= MaxLog
  /\ \/ prev = 0
     \/ prev <= Len(log) /\ log[prev].term = prevTerm

\* Receiver steps 3 and 4: an entry that conflicts with the new one is deleted
\* with all that follow it, and the new entry is appended unless present.
Merge(log, prev, entries) ==
  IF entries = <<>> THEN log
  ELSE IF prev < Len(log) /\ log[prev + 1].term = entries[1].term
       THEN log
       ELSE Append([j \in 1..prev |-> log[j]], entries[1])

Step(s, e) ==
  CASE e.tag = "Timeout" ->
         IF s.state # "Leader" /\ s.currentTerm < MaxTerm
         THEN LET c == Promote([s EXCEPT !.currentTerm = @ + 1, !.state = "Candidate",
                                         !.votedFor = s.me, !.votesGranted = {s.me}])
              IN  [node |-> c, out |-> [i \in 1..(N - 1) |-> RequestVote(c, Other(s.me, i))]]
         ELSE Quiet(s)
    [] e.tag = "RequestVote" ->
         LET u == UpdateTerm(s, e.term)
             grant == /\ e.term = u.currentTerm
                      /\ u.votedFor = Nil \/ u.votedFor = e.candidateId
                      /\ Buggy \/ UpToDate(e.lastLogTerm, e.lastLogIndex, u.log)
         IN  IF grant
             THEN Send([u EXCEPT !.votedFor = e.candidateId],
                       [tag |-> "RequestVoteResponse", to |-> e.candidateId, from |-> s.me,
                        term |-> u.currentTerm, voteGranted |-> TRUE])
             \* A refusal at the candidate's own term could change nothing there.
             ELSE IF e.term < u.currentTerm
             THEN Send(u, [tag |-> "RequestVoteResponse", to |-> e.candidateId, from |-> s.me,
                           term |-> u.currentTerm, voteGranted |-> FALSE])
             ELSE Quiet(u)
    [] e.tag = "RequestVoteResponse" ->
         LET u == UpdateTerm(s, e.term)
         IN  IF u.state = "Candidate" /\ e.term = u.currentTerm /\ e.voteGranted
             THEN Lead(Promote([u EXCEPT !.votesGranted = @ \cup {e.from}]))
             ELSE Quiet(u)
    [] e.tag = "ClientRequest" ->
         IF s.state = "Leader" /\ Len(s.log) < MaxLog
         THEN Lead(AdvanceCommit([s EXCEPT !.log = Append(@, [term |-> s.currentTerm,
                                                                val |-> e.v])]))
         ELSE Quiet(s)
    [] e.tag = "AppendEntries" ->
         LET u == UpdateTerm(s, e.term)
             f == Follow(u)
             last == e.prevLogIndex + Len(e.entries)
             g == [f EXCEPT !.log = Merge(f.log, e.prevLogIndex, e.entries),
                            !.commitIndex = IF e.leaderCommit < last
                                            THEN IF e.leaderCommit > @ THEN e.leaderCommit ELSE @
                                            ELSE IF last > @ THEN last ELSE @]
         IN  IF e.term < u.currentTerm
             THEN Send(u, AppendEntriesResponse(u, e.leaderId, FALSE, 0))
             ELSE IF u.state = "Leader" THEN Quiet(u)
             ELSE IF ~ Matches(f.log, e.prevLogIndex, e.prevLogTerm, e.entries)
             THEN Send(f, AppendEntriesResponse(f, e.leaderId, FALSE, 0))
             ELSE Send(g, AppendEntriesResponse(g, e.leaderId, TRUE, last))
    [] e.tag = "AppendEntriesResponse" ->
         LET u == UpdateTerm(s, e.term)
         IN  IF u.state = "Leader" /\ e.term = u.currentTerm
             THEN IF e.success
                  THEN Lead(AdvanceCommit(
                         [u EXCEPT !.nextIndex[e.from] = e.matchIndex + 1,
                                   !.matchIndex[e.from] = IF e.matchIndex > @ THEN e.matchIndex
                                                          ELSE @]))
                  ELSE Lead([u EXCEPT !.nextIndex[e.from] = IF @ > 1 THEN @ - 1 ELSE 1])
             ELSE Quiet(u)
    [] e.tag = "Restart" -> Quiet([Follow(s) EXCEPT !.commitIndex = 0])
=============================================================================
