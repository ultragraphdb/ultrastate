-------------------------- MODULE PriestObligations --------------------------
EXTENDS SynodPriest, Sequences
VARIABLES s, e, a1, a2, a3, a4  \* a1..a4: values of abstracted operators
\* Step evaluates, keeps the node in Node, and sends at most one Message.
OkStep == LET r == Step(s, e)
          IN  /\ r.node \in Node
              /\ Len(r.out) <= 1
              /\ \A i \in 1..Len(r.out) : r.out[i] \in Message
OracleStepCheck == Step(s, e)
Events == Event
=============================================================================
