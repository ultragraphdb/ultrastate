#
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#

# Make will use bash instead of sh
SHELL := /usr/bin/env bash

.PHONY: help
help:
	@echo ''
	@echo '    make build   	Builds the code base incrementally (fast) for dev.'
	@echo '    make check-generated	Checks the generated crates against their hashes; also regenerates'
	@echo '                     	and compares them if ULTRASTATE_GENERATOR names the generator.'
	@echo '    make check-receipts	Compares every receipt and proof record with the files it names; prints'
	@echo '                     	what differs and the target that writes it again. Runs no check.'
	@echo '    make ci-election	The election of the book as each push runs it: its crates regenerated and'
	@echo '                     	compared, every check on every state, and check-election-bug.'
	@echo '    make check-election-bug	Explores the election whose nodes forget their vote in a crash; fails'
	@echo '                     	unless it elects two leaders.'
	@echo '    make receipt-election	Every check of the election and its bug control; writes'
	@echo '                     	out/election.receipt.md if all pass.'
	@echo '    make verify-receipt-election	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make ci-synod	The Synod example as each push runs it (ci.yml): its crates regenerated and'
	@echo '                     	compared, the bug control, alpha, step agreement on every pair, equal'
	@echo '                     	successor sets on the first 300,000 states, and the scripted runs.'
	@echo '    make check-synod	Builds the Synod check crate in release and runs step agreement and equal'
	@echo '                     	successor sets on every reachable state of the cluster (minutes);'
	@echo '                     	THREADS=<n> sets the threads, every core without it.'
	@echo '    make check-synod-bug	Generates the Synod priest with Buggy = TRUE into a scratch folder and'
	@echo '                     	holds it to the spec with Buggy = FALSE; fails unless step agreement'
	@echo '                     	and equal successor sets both fail within 20,000 states.'
	@echo '    make receipt-synod	Runs the bug control, then every check of the Synod receipt (tla-rs on the'
	@echo '                     	cluster spec, alpha, the obligations, step agreement, equal successor sets)'
	@echo '                     	and writes out/paxos_single.receipt.md if all pass; THREADS=<n> as above.'
	@echo '    make verify-receipt-synod	The same runs; fails unless the committed receipt agrees above "Run".'
	@echo '    make receipt-synod-larger	The same checks on crates generated with a third decree; writes'
	@echo '                     	out/paxos_single_larger.receipt.md if all pass.'
	@echo '    make verify-receipt-synod-larger	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make receipt-multi-paxos	The same checks on the Multi-Paxos crates; writes out/paxos_multi.receipt.md.'
	@echo '    make verify-receipt-multi-paxos	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make check-multi-paxos-ballots	Explores Multi-Paxos with a ballot for each legislator;'
	@echo '                     	writes out/paxos_multi_ballots.exploration.md if it passes.'
	@echo '    make receipt-vsr	The same checks on the Viewstamped Replication crates; writes out/vsr.receipt.md.'
	@echo '    make verify-receipt-vsr	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make receipt-vsr-log	The same checks, without a bug control, on crates generated with a'
	@echo '                     	log of two entries; writes out/vsr_log.receipt.md.'
	@echo '    make verify-receipt-vsr-log	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make check-vsr-paper	Explores Viewstamped Replication with the recovery the paper publishes;'
	@echo '                     	writes out/vsr_paper.exploration.md if a committed operation is lost, and'
	@echo '                     	fails otherwise.'
	@echo '    make check-vsr-views	Explores Viewstamped Replication over two view changes after a recovery;'
	@echo '                     	writes out/vsr_views.exploration.md if it passes.'
	@echo '    make receipt-raft	The same checks on the Raft crates; writes out/raft.receipt.md.'
	@echo '    make verify-receipt-raft	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make check-raft-values	Explores Raft with two commands; writes out/raft_values.exploration.md'
	@echo '                     	if it passes.'
	@echo '    make check-raft-terms	Explores Raft over two terms, with logs of one entry; writes'
	@echo '                     	out/raft_terms.exploration.md if it passes.'
	@echo '    make check-raft-cover	Searches Raft over two terms, with logs of two entries, leaving out'
	@echo '                     	each state that one with more messages covers.'
	@echo '    make check-raft-cover-compare	Holds that search to a full exploration of two terms.'
	@echo '    make receipt-raft-sessions	The same checks on the crates that run a command once; writes'
	@echo '                     	out/raft_sessions.receipt.md. Likewise receipt-raft-reads (reads without'
	@echo '                     	a log entry) and receipt-raft-transfer (the handover of leadership).'
	@echo '    make verify-receipt-raft-sessions, -reads, -transfer	The same runs; each fails unless its'
	@echo '                     	receipt agrees above "Run".'
	@echo '    make check-raft-sessions-log, check-raft-reads-terms, check-raft-transfer-servers	Explore'
	@echo '                     	one further model of each; write out/<name>.exploration.md if they pass.'
	@echo '    make ci-multi-paxos, ci-vsr, ci-raft, ci-raft-extensions	The example as each push runs it (ci.yml): its crates'
	@echo '                     	checked, alpha, and step agreement and equal successor sets on the'
	@echo '                     	first 300,000 states.'
	@echo '    make conformance	Runs models of conformance/expected.tsv with tla-rs (TLA_RS names it) and'
	@echo '                     	compares them with TLC'"'"'s recorded results: the ci ones, and the scheduled'
	@echo '                     	ones without a current entry in conformance/scheduled.receipt.md, which'
	@echo '                     	it writes.'
	@echo '    make conformance-all	The same on every model.'
	@echo '    make check-proofs	Checks the TLAPS proofs of the examples whose record, proof/proof.receipt.md,'
	@echo '                     	is missing or not current, and writes it (scripts/install-tlapm.sh installs'
	@echo '                     	tlapm, TLA_RS names tla-rs), after refusing the broken ones in'
	@echo '                     	conformance/fixtures/proofs. scripts/proof-gate.py --all checks every one.'
	@echo '    make count   	Count LoC across the project.'
	@echo '    make fix   		Fixes linting issues as reported by clippy; fails on any left, as CI does.'
	@echo '    make format   	Formats all code according to cargo fmt style.'
	@echo '    make fuzz   		Fuzzes every target for 60 s each (scripts/fuzz.sh --seconds N TARGET ... for more).'
	@echo '    make update   	Update rust, pulls from git remote.'
	@echo '    make test   	Tests across all crates.'


.PHONY: build
build:
	@source scripts/build.sh

.PHONY: check-generated
check-generated:
	@scripts/check-generated.py

.PHONY: check-receipts
check-receipts:
	@scripts/check-receipts.sh

.PHONY: ci-election
ci-election:
	@scripts/examples.sh ci election

.PHONY: ci-synod
ci-synod:
	@scripts/examples.sh ci synod

.PHONY: ci-multi-paxos
ci-multi-paxos:
	@scripts/examples.sh ci multi-paxos

.PHONY: ci-vsr
ci-vsr:
	@scripts/examples.sh ci vsr

.PHONY: ci-raft
ci-raft:
	@scripts/examples.sh ci raft

.PHONY: ci-raft-extensions
ci-raft-extensions:
	@scripts/examples.sh ci raft-extensions

.PHONY: check-election-bug
check-election-bug:
	@scripts/examples.sh check election-bug

.PHONY: check-synod
check-synod:
	@scripts/examples.sh check synod

.PHONY: check-synod-bug
check-synod-bug:
	@scripts/examples.sh check synod-bug

.PHONY: check-multi-paxos-ballots
check-multi-paxos-ballots:
	@scripts/examples.sh check multi-paxos-ballots

.PHONY: check-vsr-paper
check-vsr-paper:
	@scripts/examples.sh check vsr-paper

.PHONY: check-vsr-views
check-vsr-views:
	@scripts/examples.sh check vsr-views

.PHONY: check-raft-values
check-raft-values:
	@scripts/examples.sh check raft-values

.PHONY: check-raft-terms
check-raft-terms:
	@scripts/examples.sh check raft-terms

.PHONY: check-raft-cover
check-raft-cover:
	@scripts/examples.sh check raft-cover

.PHONY: check-raft-cover-compare
check-raft-cover-compare:
	@scripts/examples.sh check raft-cover-compare

.PHONY: check-raft-sessions-log
check-raft-sessions-log:
	@scripts/examples.sh check raft-sessions-log

.PHONY: check-raft-reads-terms
check-raft-reads-terms:
	@scripts/examples.sh check raft-reads-terms

.PHONY: check-raft-transfer-servers
check-raft-transfer-servers:
	@scripts/examples.sh check raft-transfer-servers

.PHONY: receipt-election
receipt-election:
	@scripts/examples.sh receipt election

.PHONY: verify-receipt-election
verify-receipt-election:
	@scripts/examples.sh receipt --verify election

.PHONY: receipt-synod
receipt-synod:
	@scripts/examples.sh receipt synod

.PHONY: verify-receipt-synod
verify-receipt-synod:
	@scripts/examples.sh receipt --verify synod

.PHONY: receipt-synod-larger
receipt-synod-larger:
	@scripts/examples.sh receipt synod-larger

.PHONY: verify-receipt-synod-larger
verify-receipt-synod-larger:
	@scripts/examples.sh receipt --verify synod-larger

.PHONY: receipt-multi-paxos
receipt-multi-paxos:
	@scripts/examples.sh receipt multi-paxos

.PHONY: verify-receipt-multi-paxos
verify-receipt-multi-paxos:
	@scripts/examples.sh receipt --verify multi-paxos

.PHONY: receipt-vsr
receipt-vsr:
	@scripts/examples.sh receipt vsr

.PHONY: verify-receipt-vsr
verify-receipt-vsr:
	@scripts/examples.sh receipt --verify vsr

.PHONY: receipt-vsr-log
receipt-vsr-log:
	@scripts/examples.sh receipt vsr-log

.PHONY: verify-receipt-vsr-log
verify-receipt-vsr-log:
	@scripts/examples.sh receipt --verify vsr-log

.PHONY: receipt-raft
receipt-raft:
	@scripts/examples.sh receipt raft

.PHONY: verify-receipt-raft
verify-receipt-raft:
	@scripts/examples.sh receipt --verify raft

.PHONY: receipt-raft-sessions
receipt-raft-sessions:
	@scripts/examples.sh receipt raft-sessions

.PHONY: verify-receipt-raft-sessions
verify-receipt-raft-sessions:
	@scripts/examples.sh receipt --verify raft-sessions

.PHONY: receipt-raft-reads
receipt-raft-reads:
	@scripts/examples.sh receipt raft-reads

.PHONY: verify-receipt-raft-reads
verify-receipt-raft-reads:
	@scripts/examples.sh receipt --verify raft-reads

.PHONY: receipt-raft-transfer
receipt-raft-transfer:
	@scripts/examples.sh receipt raft-transfer

.PHONY: verify-receipt-raft-transfer
verify-receipt-raft-transfer:
	@scripts/examples.sh receipt --verify raft-transfer

.PHONY: conformance
conformance:
	@scripts/conformance-gate.py

.PHONY: conformance-all
conformance-all:
	@scripts/conformance-gate.py --all

.PHONY: check-proofs
check-proofs:
	@scripts/proof-gate.py

.PHONY: count
count:
	@source scripts/count.sh

.PHONY: fix
fix:
	@source scripts/fix.sh

.PHONY: format
format:
	@source scripts/format.sh

.PHONY: update
update:
	@source scripts/update.sh

.PHONY: test
test:
	@source scripts/test.sh

.PHONY: fuzz
fuzz:
	@scripts/fuzz.sh
