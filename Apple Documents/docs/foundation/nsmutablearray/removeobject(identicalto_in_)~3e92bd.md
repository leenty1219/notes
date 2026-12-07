---
title: "removeObject(identicalTo:in:)"
path: /documentation/foundation/nsmutablearray/removeobject(identicalto:in:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/removeobject(identicalto:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObject(identicalTo:in:)

*Instance Method*

Removes all occurrences of `anObject` within the specified range in the array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObject(identicalTo anObject: Any, in range: NSRange)
```

## Parameters

- `anObject`: The object to remove from the array within `aRange`.
- `range`: The range in the array from which to remove `anObject`.

  > **Important**
>
>  Raises an exception `NSRangeException` if `aRange` exceeds the bounds of the array.

## Discussion

This method determines a match by comparing the address of `anObject` to the addresses of objects in the receiver. If the array does not contain `anObject` within `aRange`, the method has no effect (although it does incur the overhead of searching the contents).

## See Also

### Removing Objects

- [`removeAllObjects()`](removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`remove(_:in:)`](remove(__in_)~4d261b.md) — Removes all occurrences within a specified range in the array of a given object.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`removeObjects(at:)`](removeobjects(at_)~d2689a.md) — Removes the objects at the specified indexes from the array.
- [`removeObject(identicalTo:)`](removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObjects(fromIndices:numIndices:)`](removeobjects(fromindices_numindices_)~48a02c.md) — Removes the specified number of objects from the array, beginning at the specified index. *(deprecated)*
- [`removeObjects(in:)`](removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.
