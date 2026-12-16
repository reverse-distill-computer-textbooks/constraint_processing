//! Exact count of three-colorings with propagation and branching.
type Edge = (usize, usize);
const PAIRS: [Edge; 6] = [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)];
fn count(mut d: Vec<u8>, edges: &[Edge]) -> usize {
    loop {
        let old = d.clone();
        for &(a,b) in edges {
            if d[a].count_ones() == 1 { d[b] &= !d[a]; }
            if d[b].count_ones() == 1 { d[a] &= !d[b]; }
        }
        if d.contains(&0) { return 0; }
        if old == d { break; }
    }
    let Some(i) = (0..d.len()).filter(|&i| d[i].count_ones() > 1)
        .min_by_key(|&i| d[i].count_ones()) else { return 1; };
    [1,2,4].into_iter().filter(|&c| d[i] & c != 0).map(|c| {
        let mut next = d.clone();
        next[i] = c;
        count(next, edges)
    }).sum()
}
fn oracle(d: &[u8], edges: &[Edge]) -> usize {
    (0..3usize.pow(d.len() as u32)).filter(|&mut_code| {
        let mut x = mut_code;
        let values: Vec<u8> = (0..d.len()).map(|_| {
            let c = 1 << (x % 3);
            x /= 3;
            c
        }).collect();
        d.iter().zip(&values).all(|(m,c)| m & c != 0)
            && edges.iter().all(|&(a,b)| values[a] != values[b])
    }).count()
}
fn checks() {
    for bits in 0..64 {
        let edges: Vec<Edge> = PAIRS.iter().copied().enumerate()
            .filter_map(|(i,p)| (bits & (1 << i) != 0).then_some(p)).collect();
        for first in 0..8 {
            let d = vec![first,7,3,5];
            assert_eq!(count(d.clone(), &edges), oracle(&d, &edges));
        }
    }
    println!("512 graph/domain comparisons");
}
#[test]
fn exhaustive_small_instances() { checks(); }
fn main() {
    if std::env::args().any(|s| s == "--test") { checks(); }
    else {
        println!("Triangle colorings: {}", count(vec![7;3], &[(0,1),(1,2),(0,2)]));
        println!("Four-clique colorings: {}", count(vec![7;4], &PAIRS));
    }
}
