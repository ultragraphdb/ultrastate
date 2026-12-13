\* SPDX-License-Identifier: Apache-2.0
---- MODULE Arith ----
(* The integer operators the printer translates, and their tables over every operand: two
   operands of 8 bits each, or one of 16 bits. *)
EXTENDS Integers
VARIABLE x

Node == [id : 0..1]
Message == [tag : {"Nop"}]
Event == Message
TypeOK == x \in 0..1

Add(a, b) == a + b
Sub(a, b) == a - b
Mul(a, b) == a * b
Rem(a, b) == a % b
Div(a, b) == a \div b
Less(a, b) == a < b
AtMost(a, b) == a <= b
More(a, b) == a > b
AtLeast(a, b) == a >= b
Max(a, b) == IF a > b THEN a ELSE b
Neg(a) == -a
Mod7(a) == a % 7
Half(a) == a \div 2
Poly(a) == a * a - 3 * a + 1

Byte == -128..127
Divisor == 1..255
Wide == -32768..32767

AddT == [a \in Byte |-> [b \in Byte |-> Add(a, b)]]
SubT == [a \in Byte |-> [b \in Byte |-> Sub(a, b)]]
MulT == [a \in Byte |-> [b \in Byte |-> Mul(a, b)]]
RemT == [a \in Byte |-> [b \in Divisor |-> Rem(a, b)]]
DivT == [a \in Byte |-> [b \in Divisor |-> Div(a, b)]]
LessT == [a \in Byte |-> [b \in Byte |-> Less(a, b)]]
AtMostT == [a \in Byte |-> [b \in Byte |-> AtMost(a, b)]]
MoreT == [a \in Byte |-> [b \in Byte |-> More(a, b)]]
AtLeastT == [a \in Byte |-> [b \in Byte |-> AtLeast(a, b)]]
MaxT == [a \in Byte |-> [b \in Byte |-> Max(a, b)]]
NegT == [a \in Wide |-> Neg(a)]
Mod7T == [a \in Wide |-> Mod7(a)]
HalfT == [a \in Wide |-> Half(a)]
PolyT == [a \in Wide |-> Poly(a)]
====
