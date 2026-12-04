---
title: "contains(_:)"
path: /documentation/foundation/nsarray/contains(_:)
url: https://developer.apple.com/documentation/foundation/nsarray/contains(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given object is present in the array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ anObject: Any) -> Bool
```

## Parameters

- `anObject`: An object to look for in the array.

## Return Value

[`true`](../../swift/true.md) if `anObject` is present in the array, otherwise [`false`](../../swift/false.md).

## Discussion

Starting at index `0`, each element of the array is checked for equality with `anObject` until a match is found or the end of the array is reached.  Objects are considered equal if [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) returns [`true`](../../swift/true.md).

To determine if the array contains a particular instance of an object, you can test for identity rather than equality by calling the [`indexOfObjectIdentical(to:)`](indexofobjectidentical(to_)~81a094.md) method and comparing the return value to [`NSNotFound`](../nsnotfound-9t5v2.md).

## See Also

### Related Documentation

- [`indexOfObjectIdentical(to:)`](indexofobjectidentical(to_)~81a094.md) — Returns the lowest index whose corresponding array value is identical to a given object.
- [`index(of:)`](index(of_)~d777b6.md) — Returns the lowest index whose corresponding array value is equal to a given object.

### Querying an Array

- [`count`](count.md) — The number of objects in the array.
- [`firstObject`](firstobject.md) — The first object in the array.
- [`lastObject`](lastobject.md) — The last object in the array.
- [`object(at:)`](object(at_)~332492.md) — Returns the object located at the specified index.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object at the specified index.
- [`objects(at:)`](objects(at_)~6cc4ef.md) — Returns an array containing the objects in the array at the indexes specified by a given index set.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.
