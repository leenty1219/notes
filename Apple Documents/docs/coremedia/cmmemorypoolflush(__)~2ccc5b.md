---
title: "CMMemoryPoolFlush(_:)"
path: /documentation/coremedia/cmmemorypoolflush(_:)
url: https://developer.apple.com/documentation/coremedia/cmmemorypoolflush(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMemoryPoolFlush(_:)

*Function*

Deallocates all memory the pool holds.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMemoryPoolFlush(_ pool: CMMemoryPool)
```

## Parameters

- `pool`: The memory pool to flush.

## See Also

### Managing a Memory Pool

- [`CMMemoryPoolGetAllocator(_:)`](cmmemorypoolgetallocator(__)~9874a2.md) — Returns the allocator for the memory pool.
- [`CMMemoryPoolInvalidate(_:)`](cmmemorypoolinvalidate(__)~cb7e5f.md) — Invalidates the memory pool, which causes its allocator to stop recycling memory.
