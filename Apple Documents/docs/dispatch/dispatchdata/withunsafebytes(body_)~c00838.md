---
title: "withUnsafeBytes(body:)"
path: /documentation/dispatch/dispatchdata/withunsafebytes(body:)
url: https://developer.apple.com/documentation/dispatch/dispatchdata/withunsafebytes(body:)
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# withUnsafeBytes(body:)

*Instance Method*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func withUnsafeBytes<Result, ContentType>(body: (UnsafePointer<ContentType>) throws -> Result) rethrows -> Result
```

## See Also

### Creating a Dispatch Data Structure

- [`init(bytes:)`](init(bytes_)-9lrd~c72a0a.md) — Creates a new dispatch data object from the specified memory buffer.
- [`init(bytesNoCopy:deallocator:)`](init(bytesnocopy_deallocator_)-vfoe~ba9246.md) — Creates a new dispatch data object using the specified memory buffer and deallocator.
- [`DispatchData.Deallocator`](deallocator.md) — Memory deallocators for dispatch data objects.
- [`empty`](empty.md) — A dispatch data object representing a zero-length memory region.
