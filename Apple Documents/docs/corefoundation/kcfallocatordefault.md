---
title: "kCFAllocatorDefault"
path: /documentation/corefoundation/kcfallocatordefault
url: https://developer.apple.com/documentation/corefoundation/kcfallocatordefault
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFAllocatorDefault

*Global Variable*

This is a synonym for `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFAllocatorDefault: CFAllocator!
```

## See Also

### Constants

- [`kCFAllocatorSystemDefault`](kcfallocatorsystemdefault.md) — Default system allocator.
- [`kCFAllocatorMalloc`](kcfallocatormalloc.md) — This allocator uses `malloc()`, `realloc()`, and `free()`.
- [`kCFAllocatorMallocZone`](kcfallocatormalloczone.md) — This allocator explicitly uses the default malloc zone, returned by `malloc_default_zone()`.
- [`kCFAllocatorNull`](kcfallocatornull.md) — This allocator does nothing—it allocates no memory.
- [`kCFAllocatorUseContext`](kcfallocatorusecontext.md) — Special allocator argument to [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md)—it uses the functions given in the context to allocate the allocator.
