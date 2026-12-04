---
title: "setArray(_:)"
path: /documentation/foundation/nsmutablearray/setarray(_:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/setarray(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setArray(_:)

*Instance Method*

Sets the receiving array’s elements to those in another given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setArray(_ otherArray: [Any])
```

## Parameters

- `otherArray`: The array of objects with which to replace the receiving array’s content.

## See Also

### Related Documentation

- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.
- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Adds the objects contained in another given array to the end of the receiving array’s content.

### Replacing Objects

- [`replaceObject(at:with:)`](replaceobject(at_with_)~5c4b29.md) — Replaces the object at `index` with `anObject`.
- [`replaceObjects(at:with:)`](replaceobjects(at_with_)~4de3a3.md) — Replaces the objects in the receiving array at locations specified with the objects from a given array.
- [`replaceObjects(in:withObjectsFrom:range:)`](replaceobjects(in_withobjectsfrom_range_)~d28e39.md) — Replaces the objects in the receiving array specified by one given range with the objects in another array specified by another range.
- [`replaceObjects(in:withObjectsFrom:)`](replaceobjects(in_withobjectsfrom_)~46e2ea.md) — Replaces the objects in the receiving array specified by a given range with all of the objects from a given array.
