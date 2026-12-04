---
title: "empty"
path: /documentation/dispatch/dispatchdata/empty
url: https://developer.apple.com/documentation/dispatch/dispatchdata/empty
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# empty

*Type Property*

A dispatch data object representing a zero-length memory region.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let empty: DispatchData
```

## See Also

### Creating a Dispatch Data Structure

- [`init(bytes:)`](init(bytes_)-9lrd~c72a0a.md) — Creates a new dispatch data object from the specified memory buffer.
- [`init(bytesNoCopy:deallocator:)`](init(bytesnocopy_deallocator_)-vfoe~ba9246.md) — Creates a new dispatch data object using the specified memory buffer and deallocator.
- [`withUnsafeBytes(body:)`](withunsafebytes(body_)~c00838.md)
- [`DispatchData.Deallocator`](deallocator.md) — Memory deallocators for dispatch data objects.
