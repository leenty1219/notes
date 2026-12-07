---
title: "occupied"
path: /documentation/objectivec/1808501-occupied
url: https://developer.apple.com/documentation/objectivec/1808501-occupied
kind: article
module: Objective-C Runtime
---

# occupied

*Article*

An integer specifying the total number of occupied cache buckets.

## See Also

### Fields

- [mask](1808499-mask.md) — An integer specifying the total number of allocated cache buckets (minus one). During method lookup, the Objective-C runtime uses this field to determine the index at which to begin a linear search of the `buckets` array. A pointer to a ...
- [buckets](1808503-buckets.md) — An array of pointers to [`Method`](method.md) data structures. This array may contain no more than `mask + 1` items. Note that pointers may be `NULL`, indicating that the cache bucket is unoccupied, and occupied buckets may not be contig...
