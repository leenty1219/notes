---
title: "index(of:in:)"
path: /documentation/foundation/nsarray/index(of:in:)
url: https://developer.apple.com/documentation/foundation/nsarray/index(of:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# index(of:in:)

*Instance Method*

Returns the lowest index within a specified range whose corresponding array value is equal to a given object .

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func index(of anObject: Any, in range: NSRange) -> Int
```

## Parameters

- `anObject`: An object.
- `range`: The range of indexes in the array within which to search for `anObject`.

## Return Value

The lowest index within `range` whose corresponding array value is equal to `anObject`. If none of the objects within `range` is equal to `anObject`, returns `NSNotFound`.

## Discussion

Starting at `range.location`, each element of the array is passed as an argument to an [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) message sent to `anObject` until a match is found or the end of the `range` is reached. Objects are considered equal if [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) returns [`true`](../../swift/true.md).

This method raises an [`rangeException`](../nsexceptionname/rangeexception.md) exception if the `range` parameter represents a range that doesn’t exist in the array.

## See Also

### Related Documentation

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.

### Finding Objects in an Array

- [`index(of:)`](index(of_)~d777b6.md) — Returns the lowest index whose corresponding array value is equal to a given object.
- [`indexOfObjectIdentical(to:)`](indexofobjectidentical(to_)~81a094.md) — Returns the lowest index whose corresponding array value is identical to a given object.
- [`indexOfObjectIdentical(to:in:)`](indexofobjectidentical(to_in_)~9e1d2a.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObject(passingTest:)`](indexofobject(passingtest_)~13fdcb.md) — Returns the index of the first object in the array that passes a test in a given block.
- [`indexOfObject(options:passingTest:)`](indexofobject(options_passingtest_)~c90ad0.md) — Returns the index of an object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexOfObject(at:options:passingTest:)`](indexofobject(at_options_passingtest_)~e53aab.md) — Returns the index, from a given set of indexes, of the first object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(passingTest:)`](indexesofobjects(passingtest_)~071e2b.md) — Returns the indexes of objects in the array that pass a test in a given block.
- [`indexesOfObjects(options:passingTest:)`](indexesofobjects(options_passingtest_)~024bf2.md) — Returns the indexes of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(at:options:passingTest:)`](indexesofobjects(at_options_passingtest_)~d66ea2.md) — Returns the indexes, from a given set of indexes, of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`index(of:inSortedRange:options:usingComparator:)`](index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the array using a given `NSComparator` block.
