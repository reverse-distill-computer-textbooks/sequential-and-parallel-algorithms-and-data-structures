use algorithm_toolbox::*;
fn main() {
    println!("01 product: {}", karatsuba(47, 63));
    println!("02 lower bound: {}", lower_bound(&[1, 2, 4, 4, 9], 4));
    println!("03 copying: {}", doubling_copies(9));
    let mut table = LinearSet::new(7);
    for key in [6, 13, 20] {
        table.add(key);
    }
    table.remove(13);
    println!("04 probe after delete: {}", u8::from(table.contains(20)));
    println!(
        "05 stable sort: {:?}",
        mergesort(&[(4, 0), (1, 1), (4, 2)])
            .into_iter()
            .map(|(_, v)| v)
            .collect::<Vec<_>>()
    );
    println!("06 heap: {:?}", heap_order(&[2, 4, 3, 9, 8, 6]));
    println!("07 range [4,9): {}", range_count(&[1, 2, 4, 4, 9], 4, 9));
    let (offsets, neighbors) = csr(5, &[(0, 1), (0, 3), (2, 1), (3, 2)]).unwrap();
    println!("08 CSR: {offsets:?} {neighbors:?}");
    println!("09 BFS: {:?}", bfs(&[&[1, 2], &[3], &[3], &[], &[]], 0));
    let g: &[&[(usize, u64)]] = &[&[(1, 8), (2, 2)], &[(3, 4)], &[(1, 1)], &[]];
    let d = dijkstra(g, 0);
    println!(
        "10 distances: {:?} {}",
        d.iter().map(|v| v.unwrap()).collect::<Vec<_>>(),
        u8::from(certifies_distances(g, 0, &d))
    );
    println!(
        "11 forest weight: {}",
        kruskal(5, &[(0, 1, 2), (1, 2, 1), (0, 2, 3), (2, 3, 4), (1, 3, 5)])
            .iter()
            .map(|e| e.2)
            .sum::<i64>()
    );
    println!("12 knapsack: {}", knapsack(&[(3, 5), (2, 3), (2, 3)], 4));
    println!("13 scan: {:?}", chunked_scan(&[3, 0, 5, 2], 2, 2));
    println!("14 load: {:?}", greedy_load(&[9, 8, 2, 1], 2));
}
