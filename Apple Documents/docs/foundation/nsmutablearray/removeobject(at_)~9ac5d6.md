---
title: "removeObject(at:)"
path: /documentation/foundation/nsmutablearray/removeobject(at:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/removeobject(at:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObject(at:)

*Instance Method*

Removes the object at `index` .

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObject(at index: Int)
```

## Parameters

- `index`: The index from which to remove the object in the array. The value must not exceed the bounds of the array.

  > **Important**
>
>  Raises an exception `NSRangeException` if `index` is beyond the end of the array.

## Discussion

To fill the gap, all elements beyond `index` are moved by subtracting 1 from their index.

## See Also

### Related Documentation

- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.

### Removing Objects

- [`removeAllObjects()`](removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`remove(_:in:)`](remove(__in_)~4d261b.md) — Removes all occurrences within a specified range in the array of a given object.
- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(identicalTo:)`](removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObject(identicalTo:in:)`](removeobject(identicalto_in_)~3e92bd.md) — Removes all occurrences of `anObject` within the specified range in the array.
- [`removeObjects(fromIndices:numIndices:)`](removeobjects(fromindices_numindices_)~48a02c.md) — Removes the specified number of objects from the array, beginning at the specified index. *(deprecated)*
- [`removeObjects(in:)`](removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.
