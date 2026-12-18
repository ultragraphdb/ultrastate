## ADDED Requirements

### Requirement: The proof gate on another root
`scripts/proof-gate.py` SHALL take `--root`, whose default is UltraState's root, and check every specification below it
that has a `config.path` and a `proof/` folder, with the same rules as for UltraState's examples.

#### Scenario: A component's proof in another repository
- **WHEN** `proof-gate.py --root <repo>` runs on a repository whose component has a complete proof
- **THEN** the gate passes and names the component
