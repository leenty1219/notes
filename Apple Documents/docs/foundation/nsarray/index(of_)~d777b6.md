---
title: "index(of:)"
path: /documentation/foundation/nsarray/index(of:)
url: https://developer.apple.com/documentation/foundation/nsarray/index(of:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# index(of:)

*Instance Method*

Returns the lowest index whose corresponding array value is equal to a given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func index(of anObject: Any) -> Int
```

## Parameters

- `anObject`: An object.

## Return Value

The lowest index whose corresponding array value is equal to `anObject`. If none of the objects in the array is equal to `anObject`, returns `NSNotFound`.

## Discussion

Starting at index `0`, each element of the array is passed as an argument to an [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) message sent to `anObject` until a match is found or the end of the array is reached. Objects are considered equal if [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) (declared in the [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) protocol) returns [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.

### Finding Objects in an Array

- [`index(of:in:)`](index(of_in_)~34dd7f.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObjectIdentical(to:)`](indexofobjectidentical(to_)~81a094.md) — Returns the lowest index whose corresponding array value is identical to a given object.
- [`indexOfObjectIdentical(to:in:)`](indexofobjectidentical(to_in_)~9e1d2a.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObject(passingTest:)`](indexofobject(passingtest_)~13fdcb.md) — Returns the index of the first object in the array that passes a test in a given block.
- [`indexOfObject(options:passingTest:)`](indexofobject(options_passingtest_)~c90ad0.md) — Returns the index of an object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexOfObject(at:options:passingTest:)`](indexofobject(at_options_passingtest_)~e53aab.md) — Returns the index, from a given set of indexes, of the first object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(passingTest:)`](indexesofobjects(passingtest_)~071e2b.md) — Returns the indexes of objects in the array that pass a test in a given block.
- [`indexesOfObjects(options:passingTest:)`](indexesofobjects(options_passingtest_)~024bf2.md) — Returns the indexes of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(at:options:passingTest:)`](indexesofobjects(at_options_passingtest_)~d66ea2.md) — Returns the indexes, from a given set of indexes, of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`index(of:inSortedRange:options:usingComparator:)`](index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the array using a given `NSComparator` block.
