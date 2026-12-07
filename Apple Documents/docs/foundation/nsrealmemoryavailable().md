---
title: "NSRealMemoryAvailable()"
path: /documentation/foundation/nsrealmemoryavailable()
url: https://developer.apple.com/documentation/foundation/nsrealmemoryavailable()
kind: func
module: Foundation
platforms: "iOS 2.0+ (deprecated 6.0), iPadOS 2.0+ (deprecated 6.0), Mac Catalyst 2.0+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSRealMemoryAvailable()

*Function*

Returns information about the user’s system.

**Availability:** iOS 2.0+ (deprecated 6.0), iPadOS 2.0+ (deprecated 6.0), Mac Catalyst 2.0+ (deprecated 6.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func NSRealMemoryAvailable() -> Int
```

## Return Value

The number of bytes available in RAM.

## See Also

### Memory Management

- [`NSAllocateMemoryPages(_:)`](nsallocatememorypages(__)~a5953d.md) — Allocates a new block of memory.
- [`NSCopyMemoryPages(_:_:_:)`](nscopymemorypages(______)~6914d1.md) — Copies a block of memory.
- [`NSDeallocateMemoryPages(_:_:)`](nsdeallocatememorypages(____)~61273f.md) — Deallocates the specified block of memory.
- [`NSLogPageSize()`](nslogpagesize().md) — Returns the binary log of the page size.
- [`NSPageSize()`](nspagesize().md) — Returns the number of bytes in a page.
- [`NSRoundDownToMultipleOfPageSize(_:)`](nsrounddowntomultipleofpagesize(__)~a218d3.md) — Returns the specified number of bytes rounded down to a multiple of the page size.
- [`NSRoundUpToMultipleOfPageSize(_:)`](nsrounduptomultipleofpagesize(__)~85c7fe.md) — Returns the specified number of bytes rounded up to a multiple of the page size.
