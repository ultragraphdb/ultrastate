## ADDED Requirements

### Requirement: Regeneration on another root
`scripts/check-generated.py` SHALL take `--root`, whose default is UltraState's root. Below another root it SHALL check
the generated crates of every specification it finds by its `config.path`, and run each crate's recorded command from
that root.

#### Scenario: A crate of another repository
- **WHEN** `check-generated.py --root <repo>` runs on a repository that holds one generated component
- **THEN** it checks that component's files and none of UltraState's

#### Scenario: UltraState unchanged
- **WHEN** the script runs without `--root`
- **THEN** it reports what it reported before this change
