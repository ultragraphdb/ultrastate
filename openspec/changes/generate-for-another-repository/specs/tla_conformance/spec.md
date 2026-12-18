## ADDED Requirements

### Requirement: Regeneration and receipts on another root
`scripts/check-generated.py`, `scripts/check-receipts.py` and `scripts/receipts.py` SHALL take `--root`, whose default
is UltraState's root. Below the root they SHALL find specifications by their `config.path` and read the receipt list
`conformance/receipts.tsv`; they SHALL read the refused-errors list and the tla-rs pin from UltraState's checkout.

#### Scenario: Another repository's receipts
- **WHEN** `check-receipts.py --root <repo>` runs on a repository that holds one generated component and its receipt
- **THEN** it compares that receipt with the files it names and reports it current

#### Scenario: UltraState unchanged
- **WHEN** the scripts run without `--root`
- **THEN** they report what they reported before this change
