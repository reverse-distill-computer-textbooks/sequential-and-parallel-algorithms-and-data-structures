# Python and Rust labs

Each of the 14 chapters has one runnable example in both languages. Implementations are small, standard-library-only teaching models. Graph routines use valid, zero-indexed vertices; Dijkstra takes nonnegative weights. In Rust, use representable integer inputs for the scan, load and knapsack models. The MIT-licensed examples are independent of the textbook code.

| Chapters | Experiments |
| --- | --- |
| 1–4 | Karatsuba, lower-bound search, dynamic-array copy counts, probing through tombstones |
| 5–8 | Stable merge sort, heap deletion order, half-open ranges, constructing static CSR |
| 9–12 | BFS, Dijkstra and an independent label checker, Kruskal, 0/1 knapsack |
| 13–14 | Chunked exclusive scan, greedy load assignment |

From the repository root, with Python 3.10+ and Rust 1.85 or newer:

```sh
python3 labs/toolbox.py
cargo run --quiet --locked --manifest-path labs/rust/Cargo.toml
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

The demos agree on known cases; the unit tests independently check edge cases, including a mutated shortest-path label, disconnected zero-weight cycles, and a small exhaustive tree oracle. The parallel scan models compute local prefixes in host threads and combine partial totals in order. They are not performance demonstrations: Python's default interpreter may serialize CPU work, and the Rust version has startup and combination overhead. The load-balancing lab models task costs; it is not a work-stealing implementation.

[Python source](./toolbox.py) · [Rust source](./rust/src/lib.rs)
