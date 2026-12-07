---
title: "replaceObjects(at:with:)"
path: /documentation/foundation/nsmutablearray/replaceobjects(at:with:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/replaceobjects(at:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceObjects(at:with:)

*Instance Method*

Replaces the objects in the receiving array at locations specified with the objects from a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceObjects(at indexes: IndexSet, with objects: [Any])
```

## Parameters

- `indexes`: The indexes of the objects to be replaced.
- `objects`: The objects with which to replace the objects in the receiving array at the indexes specified by `indexes`. The count of locations in `indexes` must equal the count of `objects`.

## Discussion

The indexes in `indexes` are used in the same order as the objects in `objects`.

If `objects` or `indexes` is `nil`, this method raises an exception.

## See Also

### Related Documentation

- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.

### Replacing Objects

- [`replaceObject(at:with:)`](replaceobject(at_with_)~5c4b29.md) — Replaces the object at `index` with `anObject`.
- [`replaceObjects(in:withObjectsFrom:range:)`](replaceobjects(in_withobjectsfrom_range_)~d28e39.md) — Replaces the objects in the receiving array specified by one given range with the objects in another array specified by another range.
- [`replaceObjects(in:withObjectsFrom:)`](replaceobjects(in_withobjectsfrom_)~46e2ea.md) — Replaces the objects in the receiving array specified by a given range with all of the objects from a given array.
- [`setArray(_:)`](setarray(__)~8fc8b5.md) — Sets the receiving array’s elements to those in another given array.
