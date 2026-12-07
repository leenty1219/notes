---
title: "zone"
path: /documentation/foundation/nsgarbagecollector/zone
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/zone
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# zone

*Instance Method*

Returns a zone of unscanned memory.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (NSZone *) zone;
```

## Return Value

A memory zone of memory that is not scanned.

## Discussion

The collector provides a [`NSZoneMalloc`](../nszonemalloc.md)-style allocation interface, primarily for compatibility with existing code that maintains zone affinity. Such memory is unscanned and you must free it using [`NSZoneFree`](../nszonefree.md).  This is exactly equivalent to calling [`NSAllocateCollectable`](../nsallocatecollectable.md) with the option [`NSCollectorDisabledOption`](../nscollectordisabledoption.md).

You should typically allocate garbage-collected memory using [`NSAllocateCollectable`](../nsallocatecollectable.md).
