# Finite-domain coloring lab

Run from the repository root:

```sh
python3 examples/python/coloring_csp.py
python3 examples/python/coloring_csp.py --test
rustc --edition=2021 -D warnings examples/rust/coloring_csp.rs -o /tmp/color-csp
/tmp/color-csp
/tmp/color-csp --test
rustc --edition=2021 -D warnings --test examples/rust/coloring_csp.rs -o /tmp/color-tests
/tmp/color-tests
```

Adjacency imposes distinct colors, and branching chooses a smallest remaining nonsingleton domain. The triangle with three colors has six assignments; the four-clique has none. The oracle enumerates complete assignments without invoking either propagation or the branching routine. Exhaustive checks span all 64 undirected simple graphs on four labeled vertices and the eight initial first-vertex domain masks, including the empty mask (512 fixtures).
