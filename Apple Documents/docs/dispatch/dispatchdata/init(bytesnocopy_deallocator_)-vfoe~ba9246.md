---
title: "init(bytesNoCopy:deallocator:)"
path: /documentation/dispatch/dispatchdata/init(bytesnocopy:deallocator:)-vfoe
url: https://developer.apple.com/documentation/dispatch/dispatchdata/init(bytesnocopy:deallocator:)-vfoe
kind: init
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(bytesNoCopy:deallocator:)

*Initializer*

Creates a new dispatch data object using the specified memory buffer and deallocator.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(bytesNoCopy bytes: UnsafeRawBufferPointer, deallocator: DispatchData.Deallocator = .free)
```

## Parameters

- `bytes`: A contiguous buffer of memory containing the initial data.
- `deallocator`: The deallocator responsible for releasing the memory associated with the data object. For a list of possible options, see [`DispatchData.Deallocator`](deallocator.md).

## See Also

### Creating a Dispatch Data Structure

- [`init(bytes:)`](init(bytes_)-9lrd~c72a0a.md) — Creates a new dispatch data object from the specified memory buffer.
- [`withUnsafeBytes(body:)`](withunsafebytes(body_)~c00838.md)
- [`DispatchData.Deallocator`](deallocator.md) — Memory deallocators for dispatch data objects.
- [`empty`](empty.md) — A dispatch data object representing a zero-length memory region.
