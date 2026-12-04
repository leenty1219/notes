---
title: "DispatchData.Deallocator"
path: /documentation/dispatch/dispatchdata/deallocator
url: https://developer.apple.com/documentation/dispatch/dispatchdata/deallocator
kind: enum
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchData.Deallocator

*Enumeration*

Memory deallocators for dispatch data objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum Deallocator
```

## Topics

### Deallocators

- [`DispatchData.Deallocator.free`](deallocator/free.md) — Use `free` to deallocate memory.
- [`DispatchData.Deallocator.unmap`](deallocator/unmap.md) — Use `munmap` to deallocate memory.
- [`DispatchData.Deallocator.custom(_:_:)`](deallocator/custom(____)~58ca40.md) — Use a custom deallocator.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Dispatch Data Structure

- [`init(bytes:)`](init(bytes_)-9lrd~c72a0a.md) — Creates a new dispatch data object from the specified memory buffer.
- [`init(bytesNoCopy:deallocator:)`](init(bytesnocopy_deallocator_)-vfoe~ba9246.md) — Creates a new dispatch data object using the specified memory buffer and deallocator.
- [`withUnsafeBytes(body:)`](withunsafebytes(body_)~c00838.md)
- [`empty`](empty.md) — A dispatch data object representing a zero-length memory region.
