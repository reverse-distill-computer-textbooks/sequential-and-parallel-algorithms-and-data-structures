# Sorting and partitioning

## Learning objective

Reason about comparison cost, stability and parallel decomposition.

## Concept and reasoning

Merge sort partitions the input into independent halves, then merges sorted streams. Choosing the left item first on ties preserves stability. Its recurrence T(n)=2T(n/2)+O(n) gives O(n log n) work. Independent recursive sorts can run concurrently; a sequential merge still limits span.

## Why this exists, when to use it, and alternatives

Use stable sorting for records with a prior ordering, and merges when data already has sorted runs. Quicksort partitioning can be more space-efficient in memory; pivot choice matters. Radix sorting trades comparison assumptions for bounded digit representations.

## Original worked code example

~~~python
def merge(a,b):
    i=j=0; out=[]
    while i<len(a) and j<len(b):
        if a[i]<=b[j]: out.append(a[i]); i+=1
        else: out.append(b[j]); j+=1
    return out+a[i:]+b[j:]
assert merge([1,4,4],[2,4,8])==[1,2,4,4,4,8]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why isn't parallel recursive sorting automatically logarithmic-span?

**Answer:** A sequential top-level merge has linear span; merging also needs parallel decomposition.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/978-3-030-25209-0).
