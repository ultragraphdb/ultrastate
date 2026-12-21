## ADDED Requirements

### Requirement: The proof gate on another root
`scripts/proof-gate.py` SHALL take `--root`, whose default is UltraState's root, and check every specification below it
that has a `config.path` and a `proof/` folder, with the same rules as for UltraState's examples. It SHALL plant its
errors from UltraState's fixtures, and SHALL refuse a root whose `conformance/refused/proofs.txt` or pinned tools differ
from its own, before it proves anything.

#### Scenario: A component's proof in another repository
- **WHEN** `proof-gate.py --root <repo>` runs on a repository whose component has a complete proof
- **THEN** the gate passes and names the component

#### Scenario: A root with an older list
- **WHEN** the root's `conformance/refused/proofs.txt` lacks a line that UltraState's holds
- **THEN** the gate names the file, proves nothing and writes no record
