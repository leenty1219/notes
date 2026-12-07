---
title: "CMMemoryPoolInvalidate(_:)"
path: /documentation/coremedia/cmmemorypoolinvalidate(_:)
url: https://developer.apple.com/documentation/coremedia/cmmemorypoolinvalidate(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMemoryPoolInvalidate(_:)

*Function*

Invalidates the memory pool, which causes its allocator to stop recycling memory.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMemoryPoolInvalidate(_ pool: CMMemoryPool)
```

## Parameters

- `pool`: The memory pool to invalidate.

## See Also

### Managing a Memory Pool

- [`CMMemoryPoolGetAllocator(_:)`](cmmemorypoolgetallocator(__)~9874a2.md) — Returns the allocator for the memory pool.
- [`CMMemoryPoolFlush(_:)`](cmmemorypoolflush(__)~2ccc5b.md) — Deallocates all memory the pool holds.
