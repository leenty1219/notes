---
title: "removePointer(at:)"
path: /documentation/foundation/nspointerarray/removepointer(at:)
url: https://developer.apple.com/documentation/foundation/nspointerarray/removepointer(at:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removePointer(at:)

*Instance Method*

Removes the pointer at a given index.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removePointer(at index: Int)
```

## Parameters

- `index`: The index of an element in the receiver. This value must be less than the [`count`](count.md) of the receiver.

## Discussion

Elements above `index`, including `NULL` values, slide lower.

## See Also

### Managing the Collection

- [`count`](count.md) — The number of elements in the receiver.
- [`allObjects`](allobjects.md) — All the objects in the receiver.
- [`pointer(at:)`](pointer(at_)~880492.md) — Returns the pointer at a given index.
- [`addPointer(_:)`](addpointer(__)~610962.md) — Adds a given pointer to the receiver.
- [`insertPointer(_:at:)`](insertpointer(__at_)~c8c572.md) — Inserts a pointer at a given index.
- [`replacePointer(at:withPointer:)`](replacepointer(at_withpointer_)~344ecb.md) — Replaces the pointer at a given index.
- [`compact()`](compact().md) — Removes `NULL` values from the receiver.
