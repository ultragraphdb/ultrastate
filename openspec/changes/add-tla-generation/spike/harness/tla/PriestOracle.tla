---------------------------- MODULE PriestOracle ----------------------------
EXTENDS SynodPriest
VARIABLES s, e
OracleStep == Step(s, e)
Init0 == InitNode(0)
Events == Event
=============================================================================
