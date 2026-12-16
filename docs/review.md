# Cross-chapter questions

## Does an empty domain merely suggest failure?

No. If sound propagation empties a domain, every candidate value was ruled out, so that subproblem has no solution. The converse is false for ordinary arc consistency: three vertices with two colors and pairwise disequality retain local support until search or stronger reasoning exposes the contradiction.

## How do forward checking and maintaining arc consistency differ?

Forward checking propagates the new assignment directly into unassigned neighbors. Maintaining arc consistency also allows the changed neighbors to trigger further revisions until the selected consistency condition is restored or failure occurs.

## What is the price of eliminating one variable?

Its incident factors must be combined before projection. That can build a relation over its remaining neighbors, producing fill edges and potentially large tables. Estimate cost from the elimination order and domain sizes, not degree in the unmodified graph alone.

## Why can a better solver spend longer on each node?

It may prove a larger part of the search tree impossible before branching. Record both per-node cost and total expanded nodes; neither alone determines elapsed time.

## When does a mini-bucket bound certify optimality?

A lower bound for minimization can rule out a node when it cannot beat the incumbent. It does not by itself provide a feasible solution. To prove optimality, keep a feasible incumbent and rule out all strictly better completions.

## Why not interchange max and sum in probabilistic elimination?

Summation accounts for alternatives, while maximization keeps only the best alternative. Their order generally matters. As a tiny example, for a 2×2 identity table, max of row sums is 1 while sum of column maxima is 2.
