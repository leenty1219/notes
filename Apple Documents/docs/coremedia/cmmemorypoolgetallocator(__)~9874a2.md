---
title: "CMMemoryPoolGetAllocator(_:)"
path: /documentation/coremedia/cmmemorypoolgetallocator(_:)
url: https://developer.apple.com/documentation/coremedia/cmmemorypoolgetallocator(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMMemoryPoolGetAllocator(_:)

*Function*

Returns the allocator for the memory pool.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMMemoryPoolGetAllocator(_ pool: CMMemoryPool) -> CFAllocator
```

## Parameters

- `pool`: The memory pool from which to retrieve its allocator.

## Return Value

The memory pool’s allocator.

## See Also

### Managing a Memory Pool

- [`CMMemoryPoolFlush(_:)`](cmmemorypoolflush(__)~2ccc5b.md) — Deallocates all memory the pool holds.
- [`CMMemoryPoolInvalidate(_:)`](cmmemorypoolinvalidate(__)~cb7e5f.md) — Invalidates the memory pool, which causes its allocator to stop recycling memory.
