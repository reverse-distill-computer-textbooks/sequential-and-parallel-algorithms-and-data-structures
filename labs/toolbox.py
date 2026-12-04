"""Small independent models for the textbook guide, not a performance library."""
from concurrent.futures import ThreadPoolExecutor
from collections import deque
from heapq import heappush, heappop


def karatsuba(a, b):
    if min(a, b) < 0:
        raise ValueError("unsigned operands only")
    if max(a, b) < 16:
        return a * b
    bits = max(a.bit_length(), b.bit_length()) // 2
    mask = (1 << bits) - 1
    al, ah, bl, bh = a & mask, a >> bits, b & mask, b >> bits
    z0, z2 = karatsuba(al, bl), karatsuba(ah, bh)
    z1 = karatsuba(al + ah, bl + bh) - z0 - z2
    return (z2 << (2*bits)) + (z1 << bits) + z0


def lower_bound(xs, target):
    lo, hi = 0, len(xs)
    while lo < hi:
        mid = lo + (hi-lo)//2
        if xs[mid] < target:
            lo = mid + 1
        else:
            hi = mid
    return lo


def doubling_copies(n):
    cap, copies = 1, 0
    while cap < n:
        copies += cap
        cap *= 2
    return copies


DELETED = object()


class LinearSet:
    """Fixed-size teaching set, with linear probing and tombstones."""
    def __init__(self, capacity):
        if capacity < 1:
            raise ValueError("need at least one slot")
        self.slots = [None]*capacity

    def _probe(self, key):
        for i in range(len(self.slots)):
            yield (key + i) % len(self.slots)

    def add(self, key):
        deleted = None
        for i in self._probe(key):
            slot = self.slots[i]
            if slot == key:
                return False
            if slot is DELETED and deleted is None:
                deleted = i
            if slot is None:
                self.slots[i if deleted is None else deleted] = key
                return True
        if deleted is not None:
            self.slots[deleted] = key
            return True
        raise OverflowError("table full")

    def _find(self, key):
        for i in self._probe(key):
            if self.slots[i] == key:
                return i
            if self.slots[i] is None:
                return None
        return None

    def contains(self, key):
        return self._find(key) is not None

    def remove(self, key):
        i = self._find(key)
        if i is None:
            return False
        self.slots[i] = DELETED
        return True


def mergesort(records):
    if len(records) <= 1:
        return list(records)
    cut = len(records)//2
    a, b = mergesort(records[:cut]), mergesort(records[cut:])
    i = j = 0
    out = []
    while i < len(a) and j < len(b):
        if a[i][0] <= b[j][0]:
            out.append(a[i])
            i += 1
        else:
            out.append(b[j])
            j += 1
    return out + a[i:] + b[j:]


def heap_order(keys):
    heap = []
    for key in keys:
        heappush(heap, key)
    return [heappop(heap) for _ in range(len(heap))]


def range_count(sorted_keys, lo, hi):
    return max(0, lower_bound(sorted_keys, hi)-lower_bound(sorted_keys, lo))


def csr(n, edges):
    if any(not (0 <= u < n and 0 <= v < n) for u, v in edges):
        raise ValueError("invalid graph")
    offsets = [0]*(n+1)
    for u, _ in edges:
        offsets[u+1] += 1
    for i in range(n):
        offsets[i+1] += offsets[i]
    cursor = offsets[:-1]
    neighbors = [0]*len(edges)
    for u, v in edges:
        neighbors[cursor[u]] = v
        cursor[u] += 1
    return offsets, neighbors


def bfs(graph, source):
    dist = [-1]*len(graph)
    dist[source] = 0
    q = deque([source])
    while q:
        u = q.popleft()
        for v in graph[u]:
            if dist[v] < 0:
                dist[v] = dist[u]+1
                q.append(v)
    return dist


def dijkstra(graph, source):
    # Adjacency entries (vertex, nonnegative weight); vertices must be valid.
    if any(w < 0 for edges in graph for _, w in edges):
        raise ValueError("negative edge")
    dist = [None]*len(graph)
    dist[source] = 0
    heap = [(0, source)]
    while heap:
        du, u = heappop(heap)
        if dist[u] != du:
            continue
        for v, w in graph[u]:
            alt = du+w
            if dist[v] is None or alt < dist[v]:
                dist[v] = alt
                heappush(heap, (alt, v))
    return dist


def certifies_distances(graph, source, dist):
    if len(dist) != len(graph) or not 0 <= source < len(graph) or dist[source] != 0:
        return False
    for u, edges in enumerate(graph):
        if dist[u] is None:
            continue
        for v, weight in edges:
            if dist[v] is None or dist[v] > dist[u]+weight:
                return False
    seen, q = {source}, deque([source])
    while q:
        u = q.popleft()
        for v, weight in graph[u]:
            if v not in seen and dist[v] == dist[u]+weight:
                seen.add(v)
                q.append(v)
    return all((d is not None) == (i in seen) for i, d in enumerate(dist))


def kruskal(n, edges):
    parent, size = list(range(n)), [1]*n

    def find(v):
        while v != parent[v]:
            parent[v] = parent[parent[v]]
            v = parent[v]
        return v

    forest = []
    for u, v, cost in sorted(edges, key=lambda e: e[2]):
        x, y = find(u), find(v)
        if x == y:
            continue
        if size[x] < size[y]:
            x, y = y, x
        parent[y] = x
        size[x] += size[y]
        forest.append((u, v, cost))
    return forest


def knapsack(items, capacity):
    dp = [0]*(capacity+1)
    for weight, value in items:
        for c in range(capacity, weight-1, -1):
            dp[c] = max(dp[c], value + dp[c-weight])
    return dp[-1]


def local_scan(chunk):
    out, total = [], 0
    for n in chunk:
        out.append(total)
        total += n
    return out, total


def chunked_scan(xs, chunk_size, workers):
    if min(chunk_size, workers) < 1:
        raise ValueError("positive chunk size and workers required")
    chunks = [xs[i:i+chunk_size] for i in range(0,len(xs),chunk_size)]
    out, carry = [], 0
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for partial, total in pool.map(local_scan, chunks):
            out.extend(x+carry for x in partial)
            carry += total
    return out


def greedy_load(costs, workers):
    if workers < 1 or any(c < 0 for c in costs):
        raise ValueError("positive worker count and nonnegative costs required")
    loads = [0]*workers
    for cost in costs:
        w = min(range(workers), key=loads.__getitem__)
        loads[w] += cost
    return loads


if __name__ == "__main__":
    print("01 product:", karatsuba(47,63))
    print("02 lower bound:", lower_bound([1,2,4,4,9],4))
    print("03 copying:", doubling_copies(9))
    table = LinearSet(7)
    for key in [6,13,20]: table.add(key)
    table.remove(13)
    print("04 probe after delete:", int(table.contains(20)))
    print("05 stable sort:", [v for _,v in mergesort([(4,0),(1,1),(4,2)])])
    print("06 heap:", heap_order([2,4,3,9,8,6]))
    print("07 range [4,9):", range_count([1,2,4,4,9],4,9))
    offsets, neighbors=csr(5,[(0,1),(0,3),(2,1),(3,2)])
    print("08 CSR:", offsets, neighbors)
    print("09 BFS:", bfs([[1,2],[3],[3],[],[]],0))
    g=[[(1,8),(2,2)],[(3,4)],[(1,1)],[]]
    dist=dijkstra(g,0)
    print("10 distances:", dist, int(certifies_distances(g,0,dist)))
    forest=kruskal(5,[(0,1,2),(1,2,1),(0,2,3),(2,3,4),(1,3,5)])
    print("11 forest weight:", sum(w for _,_,w in forest))
    print("12 knapsack:", knapsack([(3,5),(2,3),(2,3)],4))
    print("13 scan:", chunked_scan([3,0,5,2],2,2))
    print("14 load:", greedy_load([9,8,2,1],2))
