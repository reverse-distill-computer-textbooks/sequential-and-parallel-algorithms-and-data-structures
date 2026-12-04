# Sequential and Parallel Algorithms and Data Structures

[Read the searchable study guide](https://reverse-distill-computer-textbooks.github.io/sequential-and-parallel-algorithms-and-data-structures/). The guide follows the 14 numbered chapters of *Sequential and Parallel Algorithms and Data Structures: The Basic Toolbox* by Peter Sanders, Kurt Mehlhorn, Martin Dietzfelbinger and Roman Dementiev (Springer, 2019).

These are independent notes with original worked examples and review questions. The [authors’ detailed table of contents](https://people.mpi-inf.mpg.de/~mehlhorn/ftp/NewToolbox/Contents.pdf), [chapter resources and appendices](https://people.mpi-inf.mpg.de/~mehlhorn/ToolboxNew.html), and [publisher’s record](https://link.springer.com/book/10.1007/978-3-030-25209-0) provide the official source. No textbook code, prose, or illustrations are reproduced.

The [Python and Rust labs](labs/README.md) include correctness references, a shortest-path checker, a minimum-spanning-forest check against exhaustive search on a small graph, and a chunked prefix scan. Run from the repository root:

```sh
python3 -m unittest discover -s tests -v
cargo test --locked --manifest-path labs/rust/Cargo.toml
python3 labs/check_parity.py
```

All five original topic modules and the edition-history note remain under `notes/`, with their original bookmarks. To run the reader locally, use `python3 -m http.server 8000` and open [localhost:8000](http://localhost:8000/). The reader shares one manifest for index and sidebar, and uses pinned libraries for rendered Markdown, sanitization, and syntax highlighting.
