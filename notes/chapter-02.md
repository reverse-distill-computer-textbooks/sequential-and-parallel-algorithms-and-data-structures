# Searching and ordered structures

## Learning objective

Select structures according to query and update mix.

## Concept and reasoning

Binary search on an array maintains a half-open interval containing the insertion position. An ordered tree permits updates without shifting the entire array, but pointer chasing can harm locality. A hash table sacrifices ordering to achieve expected constant-time lookup under suitable hashing and load assumptions.

## Why this exists, when to use it, and alternatives

Use sorted arrays for read-heavy ordered data, balanced trees for frequent ordered updates and hash tables for equality lookup. No single representation dominates all workloads.

## Original worked code example

~~~python
def lower(a,x):
    lo,hi=0,len(a)
    while lo<hi:
        mid=(lo+hi)//2
        if a[mid]<x: lo=mid+1
        else: hi=mid
    return lo
assert lower([1,2,2,9],2)==1
assert lower([],3)==0
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why does lower_bound return the first matching element?

**Answer:** The invariant keeps the first position whose value is at least x in [lo,hi]. Equality shrinks the upper bound.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/978-3-030-25209-0).
