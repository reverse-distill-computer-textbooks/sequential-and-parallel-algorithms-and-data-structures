# Graph frontiers and priorities

## Learning objective

Connect data structures to graph traversal.

## Concept and reasoning

Breadth-first search visits all reachable vertices at increasing distance in an unweighted graph. Marking a vertex when discovered prevents duplicate queue insertion. For nonnegative weighted edges, Dijkstra selects the smallest tentative distance instead; negative weights invalidate that greedy argument.

## Why this exists, when to use it, and alternatives

Use BFS for unit-cost shortest paths, Dijkstra for nonnegative weights, and other shortest-path methods when negative weights occur. Parallel frontier processing requires safe deduplication of newly discovered vertices.

## Original worked code example

~~~python
from collections import deque
def bfs(g,s):
    d={s:0}; q=deque([s])
    while q:
        u=q.popleft()
        for v in g.get(u,[]):
            if v not in d:
                d[v]=d[u]+1; q.append(v)
    return d
assert bfs({0:[1,2],1:[2],2:[3]},0)=={0:0,1:1,2:1,3:2}
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why does the first visit give a shortest path?

**Answer:** FIFO order processes vertices in nondecreasing distance, so a shorter route would already have discovered the vertex.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/978-3-030-25209-0).
