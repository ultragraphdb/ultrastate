\* SPDX-License-Identifier: Apache-2.0
---- MODULE Sized ----
\* Sets over the constants N and Max, which a core may be generated for at other sizes. The first
\* are intervals, which take a size; the others are computed by tla-rs, which holds none.
EXTENDS Integers, Sequences, FiniteSets, BoundedSeq, SizedOperators
CONSTANTS N, Max, Buggy, Replaced

Slot == 0..(N - 1)
Time == 0..Max
Shifted == (N - 2 * N)..(Max - 1)
Table == [Slot -> Time]
Row == [slot : Slot, time : Time, buggy : BOOLEAN]
Kept == {1, 3}

Even == {t \in Time : t % 2 = 0}
Chosen == IF Max > 5 THEN 0..1 ELSE 0..Max
Last == N - 1
Through == 0..Last
Counted == 0..Cardinality(Slot)
OptTime == Time \cup {Max + 1}
Queue == BSeq(Kept, N)
Nested == LET bound == N IN 0..bound
Applied == 0..Twice(N)
Passed == 0..Apply(LAMBDA x : x + N)
Function[i \in 0..1] == IF i = 0 THEN Max ELSE i
Looked == 0..Function[0]
Swapped == 0..Replaced
Past == 0..(Max + 1)
Instanced == INSTANCE SizedInner WITH Bound <- N
InInstance == Instanced!Inner
With(b) == INSTANCE SizedInner WITH Bound <- b
InParameterized == With(N)!Inner
====
