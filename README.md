# Sequential and Parallel Algorithms and Data Structures — Sanders, Mehlhorn, Dietzfelbinger and Dementiev (2019)

Independent, original study guide for upper-level computer science students. This is a **starter companion**, not a complete chapter-by-chapter replacement for the source book.

## Read online

https://reverse-distill-computer-textbooks.github.io/sequential-and-parallel-algorithms-and-data-structures/ (requires GitHub Pages to be enabled).

Open Settings → Pages → Deploy from a branch → main / (root) → Save. If Pages is already enabled, no change is required. To run locally: `python3 -m http.server 8000` and visit http://localhost:8000. The reader uses CDN-hosted Markdown rendering, sanitization and syntax highlighting; internet access is needed for these libraries. Search matches words across all chapter text; chapter links are shareable.

## Study approach

Read the concept, why/when and tradeoffs; run the original examples; answer the exam question before reading its solution. Python examples use Python 3.10+; C++ examples are snippets for C++17 or CUDA where indicated, not standalone executables. Examples have not been executed as part of this commit. Check the official reference for the book's chapter sequence and fuller coverage.

- [Cost models and invariants](notes/chapter-01.md)
- [Searching and ordered structures](notes/chapter-02.md)
- [Sorting and partitioning](notes/chapter-03.md)
- [Graph frontiers and priorities](notes/chapter-04.md)
- [Prefix operations and parallel allocation](notes/chapter-05.md)
- [Edition history and further study](notes/edition-history.md)

## Reference

[Official book or author page](https://link.springer.com/book/10.1007/978-3-030-25209-0). The guide uses its own instructional organization, examples and wording. No book text or illustrations are reproduced. Existing repository license retained.
