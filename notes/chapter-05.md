# Prefix operations and parallel allocation

## Learning objective

Transform local counts into disjoint output ranges.

## Concept and reasoning

An exclusive scan returns the sum of all earlier elements. For counts [2,0,3], offsets [0,2,2] assign ranges [0,2), empty, and [2,5). This turns a shared incrementing output pointer into independent writes. A tree-based scan can achieve O(n) work and O(log n) span with associative operations.

## Why this exists, when to use it, and alternatives

Use scans in compaction, counting sort and distributed allocation. Unlike a mutex-protected counter, scan provides deterministic positions and avoids serial allocation, but requires additional passes and storage.

## Original worked code example

~~~python
def offsets(counts):
    s=0; out=[]
    for c in counts:
        out.append(s); s+=c
    return out,s
assert offsets([2,0,3])==([0,2,2],5)
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why must the combining operator be associative?

**Answer:** Different tree parenthesizations must describe the same mathematical result; floating-point sums may differ due to rounding.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/978-3-030-25209-0).
