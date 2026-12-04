---
title: "allObjects"
path: /documentation/foundation/nspointerarray/allobjects
url: https://developer.apple.com/documentation/foundation/nspointerarray/allobjects
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allObjects

*Instance Property*

All the objects in the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allObjects: [Any] { get }
```

## See Also

### Managing the Collection

- [`count`](count.md) — The number of elements in the receiver.
- [`pointer(at:)`](pointer(at_)~880492.md) — Returns the pointer at a given index.
- [`addPointer(_:)`](addpointer(__)~610962.md) — Adds a given pointer to the receiver.
- [`removePointer(at:)`](removepointer(at_)~b6b169.md) — Removes the pointer at a given index.
- [`insertPointer(_:at:)`](insertpointer(__at_)~c8c572.md) — Inserts a pointer at a given index.
- [`replacePointer(at:withPointer:)`](replacepointer(at_withpointer_)~344ecb.md) — Replaces the pointer at a given index.
- [`compact()`](compact().md) — Removes `NULL` values from the receiver.
