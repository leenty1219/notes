---
title: "kCFAllocatorMalloc"
path: /documentation/corefoundation/kcfallocatormalloc
url: https://developer.apple.com/documentation/corefoundation/kcfallocatormalloc
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFAllocatorMalloc

*Global Variable*

This allocator uses `malloc()`, `realloc()`, and `free()`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFAllocatorMalloc: CFAllocator!
```

## Discussion

Typically you should not use this allocator, use `kCFAllocatorDefault` instead. This allocator is useful as the `bytesDeallocator` in CFData or `contentsDeallocator` in CFString where the memory was obtained as a result  of `malloc` type functions.

## See Also

### Constants

- [`kCFAllocatorDefault`](kcfallocatordefault.md) — This is a synonym for `NULL`.
- [`kCFAllocatorSystemDefault`](kcfallocatorsystemdefault.md) — Default system allocator.
- [`kCFAllocatorMallocZone`](kcfallocatormalloczone.md) — This allocator explicitly uses the default malloc zone, returned by `malloc_default_zone()`.
- [`kCFAllocatorNull`](kcfallocatornull.md) — This allocator does nothing—it allocates no memory.
- [`kCFAllocatorUseContext`](kcfallocatorusecontext.md) — Special allocator argument to [`CFAllocatorCreate(_:_:)`](cfallocatorcreate(____)~62cc3b.md)—it uses the functions given in the context to allocate the allocator.
