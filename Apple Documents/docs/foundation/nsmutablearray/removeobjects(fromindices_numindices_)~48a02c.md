---
title: "removeObjects(fromIndices:numIndices:)"
path: /documentation/foundation/nsmutablearray/removeobjects(fromindices:numindices:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/removeobjects(fromindices:numindices:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 4.0), iPadOS 2.0+ (deprecated 4.0), Mac Catalyst 2.0+ (deprecated 4.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# removeObjects(fromIndices:numIndices:)

*Instance Method*

Removes the specified number of objects from the array, beginning at the specified index.

**Availability:** iOS 2.0+ (deprecated 4.0), iPadOS 2.0+ (deprecated 4.0), Mac Catalyst 2.0+ (deprecated 4.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func removeObjects(fromIndices indices: UnsafeMutablePointer<Int>, numIndices cnt: Int)
```

## Parameters

- `indices`: A C array of the indices of the objects to remove from the receiving array.
- `cnt`: The number of objects to remove from the receiving array.

## Discussion

This method is similar to [`removeObject(at:)`](removeobject(at_)~9ac5d6.md), but it allows you to efficiently remove multiple objects with a single operation. If you sort the list of indexes in ascending order, you will improve the speed of this operation.

This method cannot be sent to a remote object with distributed objects.

### Special Considerations

This deprecated method uses a C array of indices. The [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) method uses an [`NSIndexSet`](../nsindexset.md) which provides a more efficient way of indexing into an array.

## See Also

### Related Documentation

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an array, initialized with enough memory to initially hold a given number of objects.

### Removing Objects

- [`removeAllObjects()`](removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`remove(_:in:)`](remove(__in_)~4d261b.md) — Removes all occurrences within a specified range in the array of a given object.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(identicalTo:)`](removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObject(identicalTo:in:)`](removeobject(identicalto_in_)~3e92bd.md) — Removes all occurrences of `anObject` within the specified range in the array.
- [`removeObjects(in:)`](removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.
