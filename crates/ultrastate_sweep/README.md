# ultrastate_sweep

An explorer of a model's states, exhaustive by construction. A run visits
every state reachable within the model's boundary, or ends at a bound it
was given and names it; no run ends because each property has a
discovery.

The crate is a port of [stateright](https://github.com/stateright/stateright)
0.31, as the fork `marvin-hansen/stateright` has it (git `e13b7d8`). The
ported files keep stateright's MIT notice ([`LICENSE-stateright`](LICENSE-stateright))
beside the workspace's Apache-2.0 header. No compatibility with
stateright's API is promised.

## A run

```rust,ignore
let checker = model.checker().threads(4).max_depth(20).spawn_bfs().join();
let receipt = checker.assert_properties()?; // or checker.outcome()?
println!("{receipt}"); // states=…, events=…, steps=…, depth=…, sec=…
```

- `Checker::outcome` is `Ok(Receipt)` only when the frontier emptied with
  nothing cut off; else `SweepError::Bounded { bound, receipt }` names the
  bound reached: `Bound::States` (`max_states`), `Bound::Depth`
  (`max_depth`: a state at that depth had a next state not generated), or
  `Bound::Time` (`timeout`). A panic in the model is `SweepError::Panicked`;
  a path that does not replay (a nondeterministic model) is
  `SweepError::Replay`.
- A `Receipt` counts the distinct states visited, the events (actions
  offered by the states expanded), the steps (events whose next state
  exists and lies within the boundary), the greatest depth, and the time.
- `assert_properties`, `assert_any_discovery`, `assert_no_discovery` and
  `assert_discovery` return `Result`s instead of panicking.

## Kept

The `Model` trait, properties (`always`, `sometimes`, `eventually`),
breadth- and depth-first checking on several threads, symmetry reduction (`Representative`, `Rewrite`, `RewritePlan`),
visitors, reporters, the actor
framework (`Actor`, `ActorModel`, `Network`, timers, crashes, random
choices, `choice::Choice` of actors), the ordered reliable link, the
register actors, the consistency testers (`LinearizabilityTester`,
`SequentialConsistencyTester`) and their specs, `DenseNatMap`,
`HashableHashMap`, `HashableHashSet`, `VectorClock`. Every stateright
example is ported to `examples/`; each runs from its tests.

## Dropped, and why

| Dropped                                                        | Why                                                                     |
|----------------------------------------------------------------|-------------------------------------------------------------------------|
| The web Explorer (`serve`) and the on-demand checker behind it | A UI, not exploration; with it go `tiny_http` and `serde_json`          |
| `spawn` (actors over UDP)                                      | Runs actors, explores nothing; with it go `crossbeam-utils` and `serde` |
| The simulation checker and `Chooser`                           | Random walks are not exhaustive (G14); with it goes `rand`              |
| `HasDiscoveries` / `finish_when`                               | Ending a run on discoveries is what G14 removes                         |
| `format_action`, `format_step`, `as_svg`                       | Used by the Explorer only                                               |
| `log`, `parking_lot`, `id-set`, `nohash-hasher`                | Replaced by `std` and a few lines each                                  |

The dependencies left are `ahash` (fixed-seed fingerprints), `dashmap`
(the set of fingerprints the threads share) and `choice` (heterogeneous
actors under static dispatch).

## Changed

- **Exhaustive by construction.** Stateright stopped once every property
  had a discovery, and expanded no state of a model without properties.
  Here a discovery is recorded (the first, which with one thread under
  breadth first is a shortest) and the run goes on. Tests that relied on
  the early stop (a recovery test whose counter grows without end) got a
  boundary; counts that stateright reported for a stopped run (the
  single-copy register with two servers: 54) are now the whole space (62).
- **Bounds.** `target_state_count` and `target_max_depth` became
  `max_states` and `max_depth`. A depth is the number of steps from an
  initial state (stateright counted the initial state as depth 1 and did
  not check the states at the bound). A bound reached fails the outcome.
- **One sweep engine** for breadth and depth first; symmetry works in both (stateright's BFS ignored it). The path to
  each state on the frontier is
  a chain shared with its parent, so depth-first runs hold `O(states)`
  indices rather than a copy of each path. Initial states are indexed
  before the boundary filters them, so a path replays when an earlier
  initial state lies outside the boundary.
- **Static dispatch.** A visitor is a type parameter of `CheckerBuilder`,
  not a boxed trait object.
- **Layout and names.** One type per module, private fields with
  constructors and getters (`Envelope::new`, `state.actor_states()`, …),
  everything exported from the crate root. The ordered reliable link's
  types are `OrlActor`, `OrlMsg`, `OrlState`, `OrlTimer`, `OrlStorage`.
  `ActorModelAction`'s variants are ordered as the model sorts actions, so
  the derived order is the sort.
- **Fixes.** `Network::iter_all` on an ordered network repeated the first
  message of a flow for ever; it now yields each message. An ordered
  reliable link lost its wrapped actor's new state on a timer; it keeps it,
  and passes random choices on instead of `todo!()`.

Known limitation kept from stateright: an `eventually` property is checked
on acyclic paths only; a path into a state already visited is not taken as
terminal.
