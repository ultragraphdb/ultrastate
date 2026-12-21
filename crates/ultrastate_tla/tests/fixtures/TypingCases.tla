\* SPDX-License-Identifier: Apache-2.0
---- MODULE TypingCases ----
EXTENDS Integers, Sequences, TLC, BoundedSeq
CONSTANT Max
VARIABLES x, y
TypeOK == x \in 0..2
Flags == BOOLEAN
Fun[i \in 0..1] == i
Param(i) == {i}
Strings == STRING
Naturals == Nat
Mixed == [tag : {"A"}] \cup {1}
RecordBeside == [a : 0..1] \cup {1, 2}
BadTag == [tag : 0..1]
Words == {"a"} \cup {"b"}
Node == 0..2
Broken == 0..(1 \div 0)
Records == {[a |-> 1]}
Truths == {TRUE} \cup {FALSE}
Pairs == {<<1, 2>>}
Dup == {"a", "a", "b"}
Bools == {TRUE, FALSE, TRUE}
B == 0..2
Alias == B
Zero == 0
OptZ == B \cup {Zero}
NoB == -1
OptB == B \cup {NoB}
NoV == [got |-> TRUE, bal |-> 0]
Inside == {NoV} \cup [got : {TRUE}, bal : 0..1]
NoVote == [got |-> FALSE, bal |-> 0]
Slot == {NoVote} \cup [got : {TRUE}, bal : 0..1]
ThreeParts == {NoVote} \cup [got : {TRUE}, bal : 0..1] \cup {1}
SetSentinel == {B} \cup [a : 0..1]
RECURSIVE R
R == {1} \cup R
LetNested == LET K == Max  D == 0..K IN [v : D]
LetSentinel == LET None == -1 IN B \cup {None}
Big == 0..5
Small == 0..1
Given == {}
Names == {}
Pair == {}
SubNat == [f : SUBSET Nat]
Dups == [tag : {"A"}] \cup [tag : {"A"}, w : 0..1]
Anything == Any
Queue == BSeq(B, 2)
Nested == [f : [0..1 -> BSeq(BOOLEAN, 1)], q : BSeq(Slot, Max)]
Msgs == [tag : {"A"}, v : 0..1] \cup [tag : {"B"}]
Outbox == BSeq(Msgs, 1)
Empty == BSeq(B, 0)
Units == BSeq({TRUE}, 5)
Wide == BSeq(0..99, 40)
Negative == BSeq(B, 0 - 1)
LetCap == LET k == 1 IN BSeq(B, k)
SeqNat == BSeq(Nat, 2)
AllSeqs == Seq(B)
Wider == 0..(Max * 1000000000 - 1)
Shifted == (1 - Max)..(Max + -3 + 5)
Backwards == 3..Max
PastInt == 0..(Max * 2000000000)
Computed == 0..(4000000000 \div (Max * 2))
Halved == 0..(2000000000 \div Max)
Gaps == {n \in 0..9 : n % 4 = 0} \cup 8..9
====
