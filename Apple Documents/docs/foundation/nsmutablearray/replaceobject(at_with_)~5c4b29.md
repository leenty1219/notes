---
title: "replaceObject(at:with:)"
path: /documentation/foundation/nsmutablearray/replaceobject(at:with:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/replaceobject(at:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceObject(at:with:)

*Instance Method*

Replaces the object at `index` with `anObject`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceObject(at index: Int, with anObject: Any)
```

## Parameters

- `index`: The index of the object to be replaced. This value must not exceed the bounds of the array.

  > **Important**
>
>  Raises an `NSRangeException` if `index` is beyond the end of the array.
- `anObject`: The object with which to replace the object at index `index` in the array. This value must not be `nil`.

  > **Important**
>
>  Raises an `NSInvalidArgumentException` if `anObject` is `nil`.

## See Also

### Related Documentation

- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.

### Replacing Objects

- [`replaceObjects(at:with:)`](replaceobjects(at_with_)~4de3a3.md) — Replaces the objects in the receiving array at locations specified with the objects from a given array.
- [`replaceObjects(in:withObjectsFrom:range:)`](replaceobjects(in_withobjectsfrom_range_)~d28e39.md) — Replaces the objects in the receiving array specified by one given range with the objects in another array specified by another range.
- [`replaceObjects(in:withObjectsFrom:)`](replaceobjects(in_withobjectsfrom_)~46e2ea.md) — Replaces the objects in the receiving array specified by a given range with all of the objects from a given array.
- [`setArray(_:)`](setarray(__)~8fc8b5.md) — Sets the receiving array’s elements to those in another given array.
