//! Small models with exact integer data, not a production algorithms library.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub fn karatsuba(a: u64, b: u64) -> u128 {
    fn recur(a: u128, b: u128) -> u128 {
        let max = a.max(b);
        if max < 16 {
            return a * b;
        }
        let bits = (128 - max.leading_zeros()) / 2;
        let mask = (1u128 << bits) - 1;
        let (al, ah, bl, bh) = (a & mask, a >> bits, b & mask, b >> bits);
        let (z0, z2) = (recur(al, bl), recur(ah, bh));
        let z1 = recur(al + ah, bl + bh) - z0 - z2;
        (z2 << (bits * 2)) + (z1 << bits) + z0
    }
    recur(a.into(), b.into())
}

pub fn lower_bound(xs: &[i64], target: i64) -> usize {
    let (mut lo, mut hi) = (0, xs.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if xs[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

pub fn doubling_copies(n: usize) -> usize {
    let (mut cap, mut copies) = (1usize, 0);
    while cap < n {
        copies += cap;
        cap = cap.checked_mul(2).expect("capacity overflow");
    }
    copies
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Empty,
    Deleted,
    Key(usize),
}

pub struct LinearSet(Vec<Slot>);
impl LinearSet {
    pub fn new(n: usize) -> Self {
        assert!(n > 0);
        Self(vec![Slot::Empty; n])
    }
    pub fn add(&mut self, key: usize) -> Option<bool> {
        let mut deleted = None;
        for step in 0..self.0.len() {
            let i = (key % self.0.len() + step) % self.0.len();
            match self.0[i] {
                Slot::Key(k) if k == key => return Some(false),
                Slot::Deleted => {
                    deleted.get_or_insert(i);
                }
                Slot::Empty => {
                    self.0[deleted.unwrap_or(i)] = Slot::Key(key);
                    return Some(true);
                }
                _ => {}
            }
        }
        if let Some(i) = deleted {
            self.0[i] = Slot::Key(key);
            Some(true)
        } else {
            None
        }
    }
    fn find(&self, key: usize) -> Option<usize> {
        for step in 0..self.0.len() {
            let i = (key % self.0.len() + step) % self.0.len();
            if self.0[i] == Slot::Key(key) {
                return Some(i);
            }
            if self.0[i] == Slot::Empty {
                return None;
            }
        }
        None
    }
    pub fn contains(&self, key: usize) -> bool {
        self.find(key).is_some()
    }
    pub fn remove(&mut self, key: usize) -> bool {
        if let Some(i) = self.find(key) {
            self.0[i] = Slot::Deleted;
            true
        } else {
            false
        }
    }
}

pub fn mergesort(records: &[(i64, usize)]) -> Vec<(i64, usize)> {
    if records.len() <= 1 {
        return records.to_vec();
    }
    let (left, right) = records.split_at(records.len() / 2);
    let (a, b) = (mergesort(left), mergesort(right));
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::with_capacity(records.len());
    while i < a.len() && j < b.len() {
        if a[i].0 <= b[j].0 {
            out.push(a[i]);
            i += 1;
        } else {
            out.push(b[j]);
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

pub fn heap_order(keys: &[i64]) -> Vec<i64> {
    let mut heap: BinaryHeap<_> = keys.iter().copied().map(Reverse).collect();
    std::iter::from_fn(|| heap.pop().map(|r| r.0)).collect()
}

pub fn range_count(values: &[i64], lo: i64, hi: i64) -> usize {
    lower_bound(values, hi).saturating_sub(lower_bound(values, lo))
}

pub fn csr(n: usize, edges: &[(usize, usize)]) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut offsets = vec![0; n.checked_add(1)?];
    for &(u, v) in edges {
        if u >= n || v >= n {
            return None;
        }
        offsets[u + 1] += 1;
    }
    for i in 0..n {
        offsets[i + 1] += offsets[i];
    }
    let mut cursor = offsets[..n].to_vec();
    let mut neighbors = vec![0; edges.len()];
    for &(u, v) in edges {
        neighbors[cursor[u]] = v;
        cursor[u] += 1;
    }
    Some((offsets, neighbors))
}

pub fn bfs(graph: &[&[usize]], source: usize) -> Vec<i64> {
    let mut dist = vec![-1; graph.len()];
    dist[source] = 0;
    let mut q = VecDeque::from([source]);
    while let Some(u) = q.pop_front() {
        for &v in graph[u] {
            if dist[v] < 0 {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

pub fn dijkstra(graph: &[&[(usize, u64)]], source: usize) -> Vec<Option<u128>> {
    let mut dist = vec![None; graph.len()];
    dist[source] = Some(0);
    let mut heap = BinaryHeap::from([Reverse((0, source))]);
    while let Some(Reverse((du, u))) = heap.pop() {
        if dist[u] != Some(du) {
            continue;
        }
        for &(v, weight) in graph[u] {
            let alt = du + u128::from(weight);
            if dist[v].is_none_or(|dv| alt < dv) {
                dist[v] = Some(alt);
                heap.push(Reverse((alt, v)));
            }
        }
    }
    dist
}

pub fn certifies_distances(
    graph: &[&[(usize, u64)]],
    source: usize,
    dist: &[Option<u128>],
) -> bool {
    if dist.len() != graph.len() || dist.get(source) != Some(&Some(0)) {
        return false;
    }
    for (u, edges) in graph.iter().enumerate() {
        if let Some(du) = dist[u] {
            for &(v, w) in *edges {
                let Some(upper) = du.checked_add(w.into()) else {
                    return false;
                };
                if dist[v].is_none_or(|dv| dv > upper) {
                    return false;
                }
            }
        }
    }
    let mut seen = vec![false; graph.len()];
    seen[source] = true;
    let mut q = VecDeque::from([source]);
    while let Some(u) = q.pop_front() {
        for &(v, w) in graph[u] {
            if !seen[v] && dist[u].and_then(|du| du.checked_add(w.into())) == dist[v] {
                seen[v] = true;
                q.push_back(v);
            }
        }
    }
    seen.into_iter().zip(dist).all(|(s, d)| s == d.is_some())
}

pub fn kruskal(n: usize, edges: &[(usize, usize, i64)]) -> Vec<(usize, usize, i64)> {
    fn root(parent: &mut [usize], mut v: usize) -> usize {
        while v != parent[v] {
            parent[v] = parent[parent[v]];
            v = parent[v];
        }
        v
    }
    let mut ordered = edges.to_vec();
    ordered.sort_by_key(|e| e.2);
    let mut parent: Vec<_> = (0..n).collect();
    let mut size = vec![1; n];
    let mut out = Vec::new();
    for (u, v, w) in ordered {
        let (mut x, mut y) = (root(&mut parent, u), root(&mut parent, v));
        if x == y {
            continue;
        }
        if size[x] < size[y] {
            std::mem::swap(&mut x, &mut y);
        }
        parent[y] = x;
        size[x] += size[y];
        out.push((u, v, w));
    }
    out
}

pub fn knapsack(items: &[(usize, u64)], cap: usize) -> u64 {
    let mut dp = vec![0; cap + 1];
    for &(weight, value) in items {
        for c in (weight..=cap).rev() {
            dp[c] = dp[c].max(value + dp[c - weight]);
        }
    }
    dp[cap]
}

fn local_scan(chunk: &[i64]) -> (Vec<i64>, i64) {
    let mut total = 0;
    let p = chunk
        .iter()
        .map(|v| {
            let old = total;
            total += v;
            old
        })
        .collect();
    (p, total)
}

pub fn chunked_scan(xs: &[i64], chunk: usize, workers: usize) -> Vec<i64> {
    assert!(chunk > 0 && workers > 0);
    let chunks: Vec<_> = xs.chunks(chunk).collect();
    if chunks.is_empty() {
        return Vec::new();
    }
    let grain = chunks.len().div_ceil(workers);
    let local = std::thread::scope(|s| {
        let jobs: Vec<_> = chunks
            .chunks(grain)
            .map(|group| s.spawn(move || group.iter().map(|c| local_scan(c)).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter()
            .flat_map(|job| job.join().expect("scan worker"))
            .collect::<Vec<_>>()
    });
    let mut carry = 0;
    let mut result = Vec::with_capacity(xs.len());
    for (p, total) in local {
        result.extend(p.into_iter().map(|x| x + carry));
        carry += total;
    }
    result
}

pub fn greedy_load(costs: &[usize], workers: usize) -> Vec<usize> {
    assert!(workers > 0);
    let mut loads = vec![0; workers];
    for &cost in costs {
        let (w, _) = loads.iter().enumerate().min_by_key(|&(_, v)| v).unwrap();
        loads[w] += cost;
    }
    loads
}
