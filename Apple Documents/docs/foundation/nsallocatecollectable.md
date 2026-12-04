---
title: "NSAllocateCollectable"
path: /documentation/foundation/nsallocatecollectable
url: https://developer.apple.com/documentation/foundation/nsallocatecollectable
kind: func
module: Foundation
platforms: "macOS 10.0+"
---

# NSAllocateCollectable

*Function*

Allocates collectable memory.

**Availability:** macOS 10.0+

```occ
extern void *NSAllocateCollectable(NSUInteger size, NSUInteger options);
```

## Parameters

- `size`: The number of bytes of memory to allocate.
- `options`: `0` or `NSScannedOption`: A value of `0` allocates non-scanned memory; a value of `NSScannedOption` allocates scanned memory.

## Return Value

A pointer to the allocated memory, or `NULL` if the function is unable to allocate the requested memory.

## See Also

### Legacy

- [`NSGarbageCollector`](nsgarbagecollector.md) — A convenient interface to the garbage collection system. *(deprecated)*
- [`NSReallocateCollectable`](nsreallocatecollectable.md) — Reallocates collectable memory. *(deprecated)*
- [`NSMakeCollectable`](nsmakecollectable.md) — Makes a newly allocated Core Foundation object eligible for collection. *(deprecated)*
- [Memory Allocation Options](1539826-memory-allocation-options.md) — Constants used to control behavior when allocating or reallocating collectible memory.
