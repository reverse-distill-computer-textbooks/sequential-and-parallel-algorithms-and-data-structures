use algorithm_toolbox::*;

#[test]
fn multiplication_and_array_models() {
    let xs = [0, 1, 15, 16, 0x12345678, 1 << 63, u64::MAX];
    for a in xs {
        for b in xs {
            assert_eq!(karatsuba(a, b), u128::from(a) * u128::from(b));
        }
    }
    for slice in [&[][..], &[2][..], &[2, 2, 3, 5][..]] {
        for q in -1..7 {
            assert_eq!(lower_bound(slice, q), slice.partition_point(|x| *x < q));
        }
    }
    assert_eq!(
        [0, 1, 2, 3, 4, 5, 9].map(doubling_copies),
        [0, 0, 1, 3, 3, 7, 15]
    );
}

#[test]
fn tombstones_do_not_hide_duplicates() {
    let mut set = LinearSet::new(7);
    for k in [6, 13, 20] {
        assert_eq!(set.add(k), Some(true));
    }
    assert!(set.remove(13));
    assert!(set.contains(20));
    assert_eq!(set.add(20), Some(false));
    assert_eq!(set.add(27), Some(true));
    for k in [0, 1, 2, 3] {
        assert_eq!(set.add(k), Some(true));
    }
    assert_eq!(set.add(4), None);
    assert!(set.remove(20));
    assert_eq!(set.add(4), Some(true));
}

#[test]
fn sort_heap_ranges_and_csr() {
    let records: Vec<_> = (0..200).map(|i| (((i * 5) % 7) as i64, i)).collect();
    let mut expected = records.clone();
    expected.sort_by_key(|p| p.0);
    assert_eq!(mergesort(&records), expected);
    let keys: Vec<_> = records.iter().map(|p| p.0).collect();
    let sorted: Vec<_> = expected.iter().map(|p| p.0).collect();
    assert_eq!(heap_order(&keys), sorted);
    assert_eq!(
        range_count(&sorted, 2, 4),
        keys.iter().filter(|&&x| (2..4).contains(&x)).count()
    );
    assert_eq!(
        csr(5, &[(2, 0), (0, 1), (2, 2), (0, 4)]),
        Some((vec![0, 2, 2, 4, 4, 4], vec![1, 4, 0, 2]))
    );
    assert_eq!(csr(2, &[(0, 2)]), None);
}

#[test]
fn distances_and_bad_certificates() {
    assert_eq!(bfs(&[&[1, 2], &[3], &[3], &[], &[]], 0), [0, 1, 1, 2, -1]);
    let g: &[&[(usize, u64)]] = &[
        &[(1, 8), (2, 2)],
        &[(3, 4)],
        &[(1, 1)],
        &[],
        &[(5, 0)],
        &[(4, 0)],
    ];
    let d = dijkstra(g, 0);
    assert_eq!(d, [Some(0), Some(3), Some(2), Some(7), None, None]);
    assert!(certifies_distances(g, 0, &d));
    for bad in [
        [Some(0), Some(3), Some(2), Some(6), None, None],
        [Some(0), Some(8), Some(2), Some(12), None, None],
        [Some(0), Some(3), Some(2), Some(7), Some(0), Some(0)],
    ] {
        assert!(!certifies_distances(g, 0, &bad));
    }
}

#[test]
fn forest_vs_small_tree_oracle() {
    let edges = [
        (0, 1, 2),
        (1, 2, 1),
        (0, 2, 3),
        (2, 3, 4),
        (1, 3, 5),
        (0, 3, -1),
    ];
    let mut best = i64::MAX;
    for bits in 0..(1u32 << edges.len()) {
        if bits.count_ones() != 3 {
            continue;
        }
        let chosen = edges
            .iter()
            .enumerate()
            .filter_map(|(i, &e)| (bits & (1 << i) != 0).then_some(e))
            .collect::<Vec<_>>();
        let mut reached = [true, false, false, false];
        for _ in 0..3 {
            for &(a, b, _) in &chosen {
                if reached[a] || reached[b] {
                    reached[a] = true;
                    reached[b] = true;
                }
            }
        }
        if reached.into_iter().all(|x| x) {
            best = best.min(chosen.iter().map(|e| e.2).sum());
        }
    }
    let forest = kruskal(5, &edges);
    assert_eq!(forest.len(), 3);
    assert_eq!(forest.iter().map(|e| e.2).sum::<i64>(), best);
    assert_eq!(best, 2);
}

#[test]
fn knapsack_load_and_prefixes() {
    assert_eq!(knapsack(&[(3, 5), (2, 3), (2, 3)], 4), 6);
    assert_eq!(knapsack(&[(0, 3), (1, 5)], 0), 3);
    assert_eq!(greedy_load(&[9, 8, 2, 1], 2), [10, 10]);
    let big: Vec<_> = (-10..15).collect();
    for xs in [&[][..], &[9][..], &big] {
        let oracle: Vec<i64> = (0..xs.len()).map(|i| xs[..i].iter().sum()).collect();
        for chunk in [1, 3, 16, 99] {
            for workers in [1, 2, 3, 8] {
                assert_eq!(chunked_scan(xs, chunk, workers), oracle);
            }
        }
    }
}
