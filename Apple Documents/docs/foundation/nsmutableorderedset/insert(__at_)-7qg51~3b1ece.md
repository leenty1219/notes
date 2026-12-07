---
title: "insert(_:at:)"
path: /documentation/foundation/nsmutableorderedset/insert(_:at:)-7qg51
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/insert(_:at:)-7qg51
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# insert(_:at:)

*Instance Method*

Inserts the given object at the specified index of the mutable ordered set, if it is not already a member.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func insert(_ object: Any, at idx: Int)
```

## Parameters

- `object`: The object to insert into the set’s content.
- `idx`: The index in the mutable ordered set at which to insert `object`. This value must not be greater than the count of elements in the array.

  > **Important**
>
>  Important: Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `idx` is greater than the number of elements in the mutable ordered set.

## Discussion

If the object is already a member, this method has no effect. If the specified index is already occupied, the objects at that index and beyond are shifted by adding `1` to their indexes to make room for the inserted object.

## See Also

### Adding, Removing, and Reordering Entries

- [`add(_:)`](add(__)~29d7c7.md) — Appends a given object to the end of the mutable ordered set, if it is not already a member.
- [`add(_:count:)`](add(__count_)~22f47b.md) — Appends the given number of objects from a given C array to the end of the mutable ordered set.
- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Appends to the end of the mutable ordered set each object contained in a given array that is not already a member.
- [`insert(_:at:)`](insert(__at_)-3ncnm~15e75c.md) — Inserts the objects in the array at the specified indexes.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the mutable ordered set.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes a the object at the specified index from the mutable ordered set.
- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the mutable ordered set.
- [`removeObjects(in:)`](removeobjects(in_)-8h2kh~8cdaa5.md) — Removes the objects in the array from the mutable ordered set.
- [`removeObjects(in:)`](removeobjects(in_)-9jkis~76967b.md) — Removes from the mutable ordered set each of the objects within a given range.
- [`removeAllObjects()`](removeallobjects().md) — Removes all the objects from the mutable ordered set.
- [`replaceObject(at:with:)`](replaceobject(at_with_)~5c4b29.md) — Replaces the object at the specified index with the new object.
- [`replaceObjects(at:with:)`](replaceobjects(at_with_)~4de3a3.md) — Replaces the objects at the specified indexes with the new objects.
- [`replaceObjects(in:with:count:)`](replaceobjects(in_with_count_)~88f014.md) — Replaces the objects in the receiving mutable ordered set at the range with the specified number of objects from a given C array.
- [`setObject(_:at:)`](setobject(__at_)~0442f4.md) — Appends or replaces the object at the specified index.
- [`moveObjects(at:to:)`](moveobjects(at_to_)~b9ebe8.md) — Moves the objects at the specified indexes to the new location.
