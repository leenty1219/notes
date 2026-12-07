---
title: "kCFAllocatorUseContext"
path: /documentation/corefoundation/kcfallocatorusecontext
url: https://developer.apple.com/documentation/corefoundation/kcfallocatorusecontext
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFAllocatorUseContext

*Global Variable*

Special allocator argument to [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md)—it uses the functions given in the context to allocate the allocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFAllocatorUseContext: CFAllocator!
```

## See Also

### Constants

- [`kCFAllocatorDefault`](kcfallocatordefault.md) — This is a synonym for `NULL`.
- [`kCFAllocatorSystemDefault`](kcfallocatorsystemdefault.md) — Default system allocator.
- [`kCFAllocatorMalloc`](kcfallocatormalloc.md) — This allocator uses `malloc()`, `realloc()`, and `free()`.
- [`kCFAllocatorMallocZone`](kcfallocatormalloczone.md) — This allocator explicitly uses the default malloc zone, returned by `malloc_default_zone()`.
- [`kCFAllocatorNull`](kcfallocatornull.md) — This allocator does nothing—it allocates no memory.
