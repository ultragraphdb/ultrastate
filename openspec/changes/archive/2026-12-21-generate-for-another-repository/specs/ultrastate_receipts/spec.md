## MODIFIED Requirements

### Requirement: A binary for another repository
The crate SHALL build a binary, `ultrastate_receipts`, that installs with `cargo install` from a pinned commit of this
repository. Every command SHALL take `--root`, find specifications by `config.path` below it, and read the receipt list
and the lists of refused errors from that root. It SHALL read the pinned commits of tla-rs and tlapm from the root's
`conformance/pins` where that file exists, else from the places UltraState holds them, and print them with `pins`. A pin
the root does not have SHALL be reported, not fail the comparison.

#### Scenario: Run from another checkout
- **WHEN** the binary runs with `--root` set to a repository that holds one specification with a receipt
- **THEN** it compares that receipt with that repository's files and none of UltraState's

#### Scenario: A repository without a tlapm pin
- **WHEN** the root pins no tlapm and holds no TLAPS proof
- **THEN** `check` reports no proof records and does not fail for the missing pin

#### Scenario: A root that states its pins
- **WHEN** the root holds `conformance/pins` with both commits, and a proof record that names them
- **THEN** `check` compares the record with them and reports it current
