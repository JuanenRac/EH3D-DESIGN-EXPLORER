# EH3D-DESIGN-EXPLORER: status

## Current state

EH3D-DESIGN-EXPLORER is early code on a computer: a Rust library and a command line (`check`, `front`, `compare`, `branches`, `history`, `sweep`, `report`, `figures`, `collect`, `verify`) that read a set of alternatives of a design with its criteria, check it, show the place of every alternative without naming a single best one, list what differs between two alternatives and generate the grid of a parametric sweep in a fixed order. A seeded twin of the tools that compute the figures injects three failures. All of it has run only on data made by its own tests; `branches` only tells where two branches clash, and the merging of branches is not written; no requirement is validated.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 39 requirements: 33 implemented, 5 prototype, 1 planned and 0 validated. By progress: 33 done, 5 partial, 0 pending and 1 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* Which criteria the first version offers and how the user weighs them.
* How a branch of the design history becomes a study.

## What it needs from other repositories

* EH3D-PHOENIX-PCB: the design model.
* EH3D-DESIGN-VERIFIER: the checks to use as criteria.
* EH3D-DESIGN-HISTORY: the branches to compare.

## Known limits

* With `equal_within` above 0 (the default is 0, an exact comparison) equality does not carry over from one pair of alternatives to the next: three of them can beat each other in a circle, and then none of the three is in the non-dominated set, which can be empty. A test shows it (`with_a_tolerance_three_alternatives_can_beat_each_other_in_a_circle`).

## Known technical debt and omitted tests

* 112 tests of the Rust code (nine of them keep this register true) and the 68 of the base (65 of them test the shared tools of the base); the Rust tests build their own studies and never touch real data; `tests/flow.rs` checks the step of this program in the example flow (`SUITE_FLOW.md`).
* Eight of the tests run the simulation (`src/simulation.rs`): the three failures that can be injected (a crash, a figure without its source, a figure that is not finite), the comparison that leaves a failed alternative out and the recovery.
* Not tested: very large studies.
* `cargo deny` is not run yet.
