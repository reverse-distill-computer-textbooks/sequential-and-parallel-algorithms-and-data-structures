import bisect
from itertools import accumulate, combinations, product
import json
from pathlib import Path
import random
import unittest

from labs import toolbox as t


class ToolboxTests(unittest.TestCase):
    def test_arithmetic_and_bounds(self):
        rng = random.Random(67)
        inputs = [0,1,15,16,127,2**64-1]+[rng.getrandbits(64) for _ in range(12)]
        for a,b in product(inputs,repeat=2):
            self.assertEqual(t.karatsuba(a,b),a*b)
        for xs in [[],[2],[2,2,3],list(range(17))]:
            for q in range(-1,20):
                self.assertEqual(t.lower_bound(xs,q),bisect.bisect_left(xs,q))
        self.assertEqual([t.doubling_copies(n) for n in [0,1,2,3,4,5,9]],[0,0,1,3,3,7,15])

    def test_open_addressing(self):
        table=t.LinearSet(7)
        for key in [6,13,20]: self.assertTrue(table.add(key))
        self.assertTrue(table.remove(13))
        self.assertTrue(table.contains(20))
        self.assertFalse(table.add(20))
        self.assertTrue(table.add(27))
        for k in [0,1,2,3]: table.add(k)
        with self.assertRaises(OverflowError):table.add(4)
        table.remove(20)
        self.assertTrue(table.add(4))

    def test_order_and_csr(self):
        xs=[((i*5)%7,i) for i in range(231)]
        self.assertEqual(t.mergesort(xs),sorted(xs,key=lambda p:p[0]))
        keys=[p[0] for p in xs]
        self.assertEqual(t.heap_order(keys),sorted(keys))
        self.assertEqual(t.range_count(sorted(keys),2,4),sum(2<=x<4 for x in keys))
        edges=[(2,0),(0,1),(2,2),(0,4)]
        self.assertEqual(t.csr(5,edges),([0,2,2,4,4,4],[1,4,0,2]))
        with self.assertRaises(ValueError): t.csr(2,[(0,2)])

    def test_bfs_and_dijkstra_certificate(self):
        self.assertEqual(t.bfs([[1,2],[3],[3],[],[]],0),[0,1,1,2,-1])
        graph=[[(1,8),(2,2)],[(3,4)],[(1,1)],[],[(5,0)],[(4,0)]]
        dist=t.dijkstra(graph,0)
        self.assertEqual(dist,[0,3,2,7,None,None])
        self.assertTrue(t.certifies_distances(graph,0,dist))
        for bad in ([0,3,2,6,None,None],[0,8,2,12,None,None],[0,3,2,7,0,0],[0,3,2,None,None,None]):
            self.assertFalse(t.certifies_distances(graph,0,bad),bad)
        with self.assertRaises(ValueError):t.dijkstra([[(0,-1)]],0)

    def test_forest_vs_exhaustive_tree(self):
        edges=[(0,1,2),(1,2,1),(0,2,3),(2,3,4),(1,3,5),(0,3,-1)]
        def connected(chosen):
            reach={0}
            for _ in range(3):
                for u,v,_ in chosen:
                    if u in reach or v in reach: reach.update([u,v])
            return reach=={0,1,2,3}
        best=min(sum(w for _,_,w in s) for s in combinations(edges,3) if connected(s))
        got=t.kruskal(5,edges)
        self.assertEqual(len(got),3)
        self.assertTrue(connected(got))
        self.assertEqual(sum(w for _,_,w in got),best)

    def test_knapsack_and_load(self):
        items=[(3,5),(2,3),(2,3),(0,2)]
        for cap in range(10):
            best=max(sum(v for _,v in s) for size in range(5) for s in combinations(items,size)
                     if sum(w for w,_ in s)<=cap)
            self.assertEqual(t.knapsack(items,cap),best)
        self.assertEqual(t.greedy_load([9,8,2,1],2),[10,10])
        self.assertEqual(sum(t.greedy_load([4,0,2,7,9],3)),22)

    def test_chunked_scan(self):
        for xs in [[],[9],list(range(-10,15))]:
            for chunk,workers in product([1,3,16,99],[1,2,3,8]):
                self.assertEqual(t.chunked_scan(xs,chunk,workers),list(accumulate(xs,initial=0))[:-1])
        with self.assertRaises(ValueError): t.chunked_scan([1],0,1)

    def test_catalog(self):
        root=Path(__file__).resolve().parents[1]
        book=json.loads((root/"chapters.json").read_text())
        notes=[c for part in book["parts"] for sec in part["sections"] for c in sec["chapters"]]
        self.assertEqual([n["number"] for n in notes],list(range(1,15)))
        self.assertEqual(len({n["id"] for n in notes+book["modules"]}),20)
        for n in notes:
            text=(root/n["path"]).read_text()
            self.assertEqual(text.splitlines()[0],f'# {n["number"]} · {n["title"]}')
            self.assertIn(n["source"],text)
            self.assertIn("## Exam checks",text)
