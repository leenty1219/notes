---
title: "exchangeObject(at:withObjectAt:)"
path: /documentation/foundation/nsmutableorderedset/exchangeobject(at:withobjectat:)
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/exchangeobject(at:withobjectat:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# exchangeObject(at:withObjectAt:)

*Instance Method*

Exchanges the object at the specified index with the object at the other index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func exchangeObject(at idx1: Int, withObjectAt idx2: Int)
```

## Parameters

- `idx1`: The index of the first object.

  > **Important**
>
>  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if index is beyond the end of the mutable ordered set.
- `idx2`: The index of the second object.

  > **Important**
>
>  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if index is beyond the end of the mutable ordered set.

## See Also

### Adding, Removing, and Reordering Entries

- [`add(_:)`](add(__)~29d7c7.md) — Appends a given object to the end of the mutable ordered set, if it is not already a member.
- [`add(_:count:)`](add(__count_)~22f47b.md) — Appends the given number of objects from a given C array to the end of the mutable ordered set.
- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Appends to the end of the mutable ordered set each object contained in a given array that is not already a member.
- [`insert(_:at:)`](insert(__at_)-7qg51~3b1ece.md) — Inserts the given object at the specified index of the mutable ordered set, if it is not already a member.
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
