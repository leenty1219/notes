---
title: "NSCopyMemoryPages(_:_:_:)"
path: /documentation/foundation/nscopymemorypages(_:_:_:)
url: https://developer.apple.com/documentation/foundation/nscopymemorypages(_:_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCopyMemoryPages(_:_:_:)

*Function*

Copies a block of memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSCopyMemoryPages(_ source: UnsafeRawPointer, _ dest: UnsafeMutableRawPointer, _ bytes: Int)
```

## Discussion

Copies (or copies on write) `byteCount` bytes from `source` to `destination`.

## See Also

### Memory Management

- [`NSAllocateMemoryPages(_:)`](nsallocatememorypages(__)~a5953d.md) — Allocates a new block of memory.
- [`NSDeallocateMemoryPages(_:_:)`](nsdeallocatememorypages(____)~61273f.md) — Deallocates the specified block of memory.
- [`NSLogPageSize()`](nslogpagesize().md) — Returns the binary log of the page size.
- [`NSPageSize()`](nspagesize().md) — Returns the number of bytes in a page.
- [`NSRealMemoryAvailable()`](nsrealmemoryavailable().md) — Returns information about the user’s system. *(deprecated)*
- [`NSRoundDownToMultipleOfPageSize(_:)`](nsrounddowntomultipleofpagesize(__)~a218d3.md) — Returns the specified number of bytes rounded down to a multiple of the page size.
- [`NSRoundUpToMultipleOfPageSize(_:)`](nsrounduptomultipleofpagesize(__)~85c7fe.md) — Returns the specified number of bytes rounded up to a multiple of the page size.
