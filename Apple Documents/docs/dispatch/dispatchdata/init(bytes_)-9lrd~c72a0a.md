---
title: "init(bytes:)"
path: /documentation/dispatch/dispatchdata/init(bytes:)-9lrd
url: https://developer.apple.com/documentation/dispatch/dispatchdata/init(bytes:)-9lrd
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(bytes:)

*Initializer*

Creates a new dispatch data object from the specified memory buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(bytes buffer: UnsafeRawBufferPointer)
```

## Parameters

- `buffer`: A contiguous buffer of memory containing the initial data.

## See Also

### Creating a Dispatch Data Structure

- [`init(bytesNoCopy:deallocator:)`](init(bytesnocopy_deallocator_)-vfoe~ba9246.md) — Creates a new dispatch data object using the specified memory buffer and deallocator.
- [`withUnsafeBytes(body:)`](withunsafebytes(body_)~c00838.md)
- [`DispatchData.Deallocator`](deallocator.md) — Memory deallocators for dispatch data objects.
- [`empty`](empty.md) — A dispatch data object representing a zero-length memory region.
