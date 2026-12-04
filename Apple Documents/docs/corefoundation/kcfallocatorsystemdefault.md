---
title: "kCFAllocatorSystemDefault"
path: /documentation/corefoundation/kcfallocatorsystemdefault
url: https://developer.apple.com/documentation/corefoundation/kcfallocatorsystemdefault
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFAllocatorSystemDefault

*Global Variable*

Default system allocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFAllocatorSystemDefault: CFAllocator!
```

## Discussion

You rarely need to use this.

## See Also

### Constants

- [`kCFAllocatorDefault`](kcfallocatordefault.md) — This is a synonym for `NULL`.
- [`kCFAllocatorMalloc`](kcfallocatormalloc.md) — This allocator uses `malloc()`, `realloc()`, and `free()`.
- [`kCFAllocatorMallocZone`](kcfallocatormalloczone.md) — This allocator explicitly uses the default malloc zone, returned by `malloc_default_zone()`.
- [`kCFAllocatorNull`](kcfallocatornull.md) — This allocator does nothing—it allocates no memory.
- [`kCFAllocatorUseContext`](kcfallocatorusecontext.md) — Special allocator argument to [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md)—it uses the functions given in the context to allocate the allocator.
