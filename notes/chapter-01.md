# Cost models and invariants

## Learning objective

Separate work, span and correctness.

## Concept and reasoning

Work W counts all operations; span S counts the longest dependency path. On p ideal processors execution time is at least max(W/p,S). A balanced reduction performs n-1 combines but has logarithmic depth, whereas a chain has linear depth. A loop invariant specifies what remains true before and after every iteration.

## Why this exists, when to use it, and alternatives

Use work-span analysis when tasks can execute concurrently. Unlike sequential Big-O, it reveals bottlenecks even with unlimited processors. Include scheduling and communication costs when predicting actual performance.

## Original worked code example

~~~python
def reduction_levels(n):
    levels=[]
    while n>1:
        levels.append(n//2)
        n=(n+1)//2
    return levels
assert reduction_levels(8)==[4,2,1]
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** For eight inputs, what are W and S in a balanced sum?

**Answer:** Seven additions and three dependent addition stages.

## Further reading

[Book reference and table of contents](https://link.springer.com/book/10.1007/978-3-030-25209-0).
