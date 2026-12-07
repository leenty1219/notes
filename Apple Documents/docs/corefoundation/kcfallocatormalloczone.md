---
title: "kCFAllocatorMallocZone"
path: /documentation/corefoundation/kcfallocatormalloczone
url: https://developer.apple.com/documentation/corefoundation/kcfallocatormalloczone
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFAllocatorMallocZone

*Global Variable*

This allocator explicitly uses the default malloc zone, returned by `malloc_default_zone()`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFAllocatorMallocZone: CFAllocator!
```

## Discussion

You should only use this when an object is safe to be allocated in non-scanned memory.

## See Also

### Constants

- [`kCFAllocatorDefault`](kcfallocatordefault.md) — This is a synonym for `NULL`.
- [`kCFAllocatorSystemDefault`](kcfallocatorsystemdefault.md) — Default system allocator.
- [`kCFAllocatorMalloc`](kcfallocatormalloc.md) — This allocator uses `malloc()`, `realloc()`, and `free()`.
- [`kCFAllocatorNull`](kcfallocatornull.md) — This allocator does nothing—it allocates no memory.
- [`kCFAllocatorUseContext`](kcfallocatorusecontext.md) — Special allocator argument to [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md)—it uses the functions given in the context to allocate the allocator.
