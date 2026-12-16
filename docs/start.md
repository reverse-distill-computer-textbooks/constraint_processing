# Start here

Three distinct strategies organize this guide: remove unsupported choices, branch only when reasoning stalls, or eliminate a variable while keeping the relation it leaves behind.

![Propagation, branching and elimination](../diagrams/three-methods.svg)

See [representation](02.md), [propagation](03.md), [elimination](04.md), and the later [decomposition chapter](09.md) for how graph structure changes costs.

## Color propagation lab

Use a tiny graph coloring instance to learn why an unsupported domain value can be removed, and why many arc-consistent domains still need search. The lab compares exact counts with complete assignment enumeration.

- [Python source](../examples/python/coloring_csp.py)
- [Rust source](../examples/rust/coloring_csp.rs)

## Check the assumptions

This lab uses only symmetric binary disequality. For an arbitrary binary table, check that each remaining value has a supporting neighbor value under that table; singleton subtraction alone isn't general propagation. Treat local consistency as a reduction in work, not a guarantee of global satisfiability.

[Lab commands](../labs/README.md) · [Synthesis questions](review.md)
