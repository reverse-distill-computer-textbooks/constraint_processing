"""Count three-colorings with propagation and early branching."""
from itertools import product
import sys

def count(domains, edges):
    d = list(domains)
    while True:
        old = d[:]
        for a, b in edges:
            if d[a].bit_count() == 1:
                d[b] &= ~d[a]
            if d[b].bit_count() == 1:
                d[a] &= ~d[b]
        if not all(d):
            return 0
        if d == old:
            break
    candidates = [i for i, m in enumerate(d) if m.bit_count() > 1]
    if not candidates:
        return 1
    i = min(candidates, key=lambda i: d[i].bit_count())
    return sum(count(d[:i] + [c] + d[i+1:], edges)
               for c in (1, 2, 4) if d[i] & c)

def oracle(d, edges):
    return sum(all(m & c for m, c in zip(d, x))
               and all(x[a] != x[b] for a, b in edges)
               for x in product((1, 2, 4), repeat=len(d)))

PAIRS = [(a,b) for a in range(4) for b in range(a+1,4)]

def test():
    for bits in range(64):
        edges = [p for i,p in enumerate(PAIRS) if bits & (1 << i)]
        for first in range(8):
            d = [first, 7, 3, 5]
            assert count(d, edges) == oracle(d, edges)
    print("512 graph/domain comparisons")

if __name__ == "__main__":
    if "--test" in sys.argv:
        test()
    else:
        print(f"Triangle colorings: {count([7]*3, [(0,1),(1,2),(0,2)])}")
        print(f"Four-clique colorings: {count([7]*4, PAIRS)}")
