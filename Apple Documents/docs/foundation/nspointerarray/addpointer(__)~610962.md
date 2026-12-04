---
title: "addPointer(_:)"
path: /documentation/foundation/nspointerarray/addpointer(_:)
url: https://developer.apple.com/documentation/foundation/nspointerarray/addpointer(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addPointer(_:)

*Instance Method*

Adds a given pointer to the receiver.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addPointer(_ pointer: UnsafeMutableRawPointer?)
```

## Parameters

- `pointer`: The pointer to add. This value may be `NULL`.

## Discussion

`pointer` is added at index [`count`](count.md).

## See Also

### Managing the Collection

- [`count`](count.md) — The number of elements in the receiver.
- [`allObjects`](allobjects.md) — All the objects in the receiver.
- [`pointer(at:)`](pointer(at_)~880492.md) — Returns the pointer at a given index.
- [`removePointer(at:)`](removepointer(at_)~b6b169.md) — Removes the pointer at a given index.
- [`insertPointer(_:at:)`](insertpointer(__at_)~c8c572.md) — Inserts a pointer at a given index.
- [`replacePointer(at:withPointer:)`](replacepointer(at_withpointer_)~344ecb.md) — Replaces the pointer at a given index.
- [`compact()`](compact().md) — Removes `NULL` values from the receiver.
