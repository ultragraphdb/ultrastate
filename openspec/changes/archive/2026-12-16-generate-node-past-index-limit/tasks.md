## 1. Generate

- [x] 1.1 Leave the index of `Message` out of a node without a cluster or a set of messages when an index cannot
  number it, and say so in the crate's documentation
- [x] 1.2 Hold a domain of more than 65,536 values without a gap as a range; refuse a function over one
- [x] 1.3 Leave `LOCAL_EVENT` out of a node without a cluster past 65,536 values

## 2. Check

- [x] 2.1 Test each limit at its boundary, and that a cluster and a set of messages are refused as before
- [x] 2.2 Hold the Synod priest with 100,001 ballots to `tla-rs` on the steps of one ballot near the bound
- [x] 2.3 Confirm with `make check-generated` that no committed crate changes
