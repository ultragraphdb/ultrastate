## Why

The generator numbers every value of `Message`, so that a set of messages takes a bit per value, and
refuses a `Message` of more than 2^20 values. Only a cluster's network and a state that holds a set
of messages need that number. A node generated without its cluster needs none, yet is refused too:
single-decree Paxos with 3 priests and 2 decrees stops at 196 ballots. A program that calls `step`
needs far more.

## What Changes

- **A node without a cluster, none of whose types is a set of messages, is generated whatever the
  size of `Message`.** Past 2^20 values, or with a field an index does not number, the crate leaves
  out `COUNT`, `index` and `from_index`, and its documentation says why.
- **The refusal stays** for a cluster and for a set of messages.
- **A domain of more than 65,536 values without a gap** is a range in its constant and where the
  code iterates over it, instead of a list. A function over such a domain is refused.
- **`LOCAL_EVENT` is left out** of a node without a cluster past 65,536 values, and the crate's
  documentation says so.

A crate within these limits is generated as before, byte for byte.

## Capabilities

### Modified Capabilities
- `tla_generator`: when a union needs an index, and how large domains are held.

## Impact

- `ultrastate_codegen`: the type table, the generator and the crate's documentation.
- No change to a committed crate, a specification or a receipt.
- **Not lifted:** `ultrastate_tla` lists every value of an integer domain, so memory grows with the
  largest domain: 3 GB for a million ballots, 30 GB for ten million. The obligations do not fit
  their budget at such sizes, so the crate is generated with `--skip_obligations`, as its header
  records.
