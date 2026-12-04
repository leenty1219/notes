---
title: "remove(_:in:)"
path: /documentation/foundation/nsmutablearray/remove(_:in:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/remove(_:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:in:)

*Instance Method*

Removes all occurrences within a specified range in the array of a given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ anObject: Any, in range: NSRange)
```

## Parameters

- `anObject`: The object to be removed from the array’s content.
- `range`: The range from which to remove `anObject`.

  > **Important**
>
>  Raises an exception `NSRangeException` if `aRange` exceeds the bounds of the array.

## Discussion

Matches are determined by comparing `anObject` to the objects in the receiver using the `isEqual:` method. If the array does not contain `anObject` within `aRange`, the method has no effect (although it does incur the overhead of searching the contents).

## See Also

### Removing Objects

- [`removeAllObjects()`](removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(identicalTo:)`](removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObject(identicalTo:in:)`](removeobject(identicalto_in_)~3e92bd.md) — Removes all occurrences of `anObject` within the specified range in the array.
- [`removeObjects(fromIndices:numIndices:)`](removeobjects(fromindices_numindices_)~48a02c.md) — Removes the specified number of objects from the array, beginning at the specified index. *(deprecated)*
- [`removeObjects(in:)`](removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.
