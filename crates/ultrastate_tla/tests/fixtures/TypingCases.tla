\* SPDX-License-Identifier: Apache-2.0
---- MODULE TypingCases ----
EXTENDS Integers, Sequences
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
Broken == 0..(1 \div 0)
Node == 0..2
====
