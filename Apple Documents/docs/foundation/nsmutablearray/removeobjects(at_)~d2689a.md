---
title: "removeObjects(at:)"
path: /documentation/foundation/nsmutablearray/removeobjects(at:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/removeobjects(at:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObjects(at:)

*Instance Method*

Removes the objects at the specified indexes from the array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObjects(at indexes: IndexSet)
```

## Parameters

- `indexes`: The indexes of the objects to remove from the array. The locations specified by `indexes` must lie within the bounds of the array.

## Discussion

This method is similar to [`removeObject(at:)`](removeobject(at_)~9ac5d6.md), but allows you to efficiently remove multiple objects with a single operation. `indexes` specifies the locations of objects to be removed given the state of the array when the method is invoked, as illustrated in the following example:

```objc
NSMutableArray *array = [NSMutableArray arrayWithObjects: @"one", @"a", @"two", @"b", @"three", @"four", nil];
NSMutableIndexSet *indexes = [NSMutableIndexSet indexSetWithIndex:1];
[indexes addIndex:3];
[array removeObjectsAtIndexes:indexes];
NSLog(@"array: %@", array);
 
// Output: array: (one, two, three, four)
```

If `indexes` is `nil`, this method raises an exception.

## See Also

### Related Documentation

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an array, initialized with enough memory to initially hold a given number of objects.

### Removing Objects

- [`removeAllObjects()`](removeallobjects().md) — Empties the array of all its elements.
- [`removeLastObject()`](removelastobject().md) — Removes the object with the highest-valued index in the array
- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`remove(_:in:)`](remove(__in_)~4d261b.md) — Removes all occurrences within a specified range in the array of a given object.
- [`removeObject(at:)`](removeobject(at_)~9ac5d6.md) — Removes the object at `index` .
- [`removeObject(identicalTo:)`](removeobject(identicalto_)~f3e74c.md) — Removes all occurrences of a given object in the array.
- [`removeObject(identicalTo:in:)`](removeobject(identicalto_in_)~3e92bd.md) — Removes all occurrences of `anObject` within the specified range in the array.
- [`removeObjects(fromIndices:numIndices:)`](removeobjects(fromindices_numindices_)~48a02c.md) — Removes the specified number of objects from the array, beginning at the specified index. *(deprecated)*
- [`removeObjects(in:)`](removeobjects(in_)-4yb26~9947f7.md) — Removes from the receiving array the objects in another given array.
- [`removeObjects(in:)`](removeobjects(in_)-1udmn~bcb40f.md) — Removes from the array each of the objects within a given range.
