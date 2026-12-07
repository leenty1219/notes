---
title: "replaceObjects(in:withObjectsFrom:range:)"
path: /documentation/foundation/nsmutablearray/replaceobjects(in:withobjectsfrom:range:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/replaceobjects(in:withobjectsfrom:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceObjects(in:withObjectsFrom:range:)

*Instance Method*

Replaces the objects in the receiving array specified by one given range with the objects in another array specified by another range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceObjects(in range: NSRange, withObjectsFrom otherArray: [Any], range otherRange: NSRange)
```

## Parameters

- `range`: The range of objects to be replaced in (or removed from) the receiving array.
- `otherArray`: The array of objects from which to select replacements for the objects in `aRange`.
- `otherRange`: The range of objects be selected from `otherArray` as replacements for the objects in `aRange`.

## Discussion

The lengths of `aRange` and `otherRange` don’t have to be equal: If `aRange` is longer than `otherRange`, the extra objects in the receiving array are removed; if `otherRange` is longer than `aRange`, the extra objects from `otherArray` are inserted into the receiving array.

## See Also

### Related Documentation

- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.

### Replacing Objects

- [`replaceObject(at:with:)`](replaceobject(at_with_)~5c4b29.md) — Replaces the object at `index` with `anObject`.
- [`replaceObjects(at:with:)`](replaceobjects(at_with_)~4de3a3.md) — Replaces the objects in the receiving array at locations specified with the objects from a given array.
- [`replaceObjects(in:withObjectsFrom:)`](replaceobjects(in_withobjectsfrom_)~46e2ea.md) — Replaces the objects in the receiving array specified by a given range with all of the objects from a given array.
- [`setArray(_:)`](setarray(__)~8fc8b5.md) — Sets the receiving array’s elements to those in another given array.
