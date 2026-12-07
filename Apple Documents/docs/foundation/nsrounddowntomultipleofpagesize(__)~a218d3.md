---
title: "NSRoundDownToMultipleOfPageSize(_:)"
path: /documentation/foundation/nsrounddowntomultipleofpagesize(_:)
url: https://developer.apple.com/documentation/foundation/nsrounddowntomultipleofpagesize(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSRoundDownToMultipleOfPageSize(_:)

*Function*

Returns the specified number of bytes rounded down to a multiple of the page size.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSRoundDownToMultipleOfPageSize(_ bytes: Int) -> Int
```

## Return Value

In bytes, the multiple of the page size that is closest to, but not greater than, `byteCount` (that is, the number of bytes rounded down to a multiple of the page size).

## See Also

### Memory Management

- [`NSAllocateMemoryPages(_:)`](nsallocatememorypages(__)~a5953d.md) — Allocates a new block of memory.
- [`NSCopyMemoryPages(_:_:_:)`](nscopymemorypages(______)~6914d1.md) — Copies a block of memory.
- [`NSDeallocateMemoryPages(_:_:)`](nsdeallocatememorypages(____)~61273f.md) — Deallocates the specified block of memory.
- [`NSLogPageSize()`](nslogpagesize().md) — Returns the binary log of the page size.
- [`NSPageSize()`](nspagesize().md) — Returns the number of bytes in a page.
- [`NSRealMemoryAvailable()`](nsrealmemoryavailable().md) — Returns information about the user’s system. *(deprecated)*
- [`NSRoundUpToMultipleOfPageSize(_:)`](nsrounduptomultipleofpagesize(__)~85c7fe.md) — Returns the specified number of bytes rounded up to a multiple of the page size.
