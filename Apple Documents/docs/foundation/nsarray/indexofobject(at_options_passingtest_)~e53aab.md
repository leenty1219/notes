---
title: "indexOfObject(at:options:passingTest:)"
path: /documentation/foundation/nsarray/indexofobject(at:options:passingtest:)
url: https://developer.apple.com/documentation/foundation/nsarray/indexofobject(at:options:passingtest:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexOfObject(at:options:passingTest:)

*Instance Method*

Returns the index, from a given set of indexes, of the first object in the array that passes a test in a given block for a given set of enumeration options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func indexOfObject(at s: IndexSet, options opts: NSEnumerationOptions = [], passingTest predicate: (Any, Int, UnsafeMutablePointer<ObjCBool>) -> Bool) -> Int
```

## Parameters

- `s`: The indexes of the objects over which to enumerate.
- `opts`: A bit mask that specifies the options for the enumeration (whether it should be performed concurrently and whether it should be performed in reverse order).
- `predicate`: The block to apply to elements in the array.

  The block takes three arguments:

  - **obj**: The element in the array.
- **idx**: The index of the element in the array.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further enumeration of the array. If a block stops further enumeration, that block continues to run until it’s finished. When the `NSEnumerationConcurrent` enumeration option is specified, enumeration stops after all of the currently running blocks finish. The `stop` argument is an out-only argument. You should only ever set this Boolean to [`true`](../../swift/true.md) within the block.

  The block returns a Boolean value that indicates whether `obj` passed the test.

## Return Value

The lowest index whose corresponding value in the array passes the test specified by `predicate`. If no objects in the array pass the test, returns `NSNotFound`.

## Discussion

By default, the enumeration starts with the first object and continues serially through the array to the last element specified by `indexSet`. You can specify [`concurrent`](../nsenumerationoptions/concurrent.md) and/or [`reverse`](../nsenumerationoptions/reverse.md) as enumeration options to modify this behavior.

> **Important**
>
>  If the block parameter or `indexSet` is `nil` this method will raise an exception.

## See Also

### Finding Objects in an Array

- [`index(of:)`](index(of_)~d777b6.md) — Returns the lowest index whose corresponding array value is equal to a given object.
- [`index(of:in:)`](index(of_in_)~34dd7f.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObjectIdentical(to:)`](indexofobjectidentical(to_)~81a094.md) — Returns the lowest index whose corresponding array value is identical to a given object.
- [`indexOfObjectIdentical(to:in:)`](indexofobjectidentical(to_in_)~9e1d2a.md) — Returns the lowest index within a specified range whose corresponding array value is equal to a given object .
- [`indexOfObject(passingTest:)`](indexofobject(passingtest_)~13fdcb.md) — Returns the index of the first object in the array that passes a test in a given block.
- [`indexOfObject(options:passingTest:)`](indexofobject(options_passingtest_)~c90ad0.md) — Returns the index of an object in the array that passes a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(passingTest:)`](indexesofobjects(passingtest_)~071e2b.md) — Returns the indexes of objects in the array that pass a test in a given block.
- [`indexesOfObjects(options:passingTest:)`](indexesofobjects(options_passingtest_)~024bf2.md) — Returns the indexes of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`indexesOfObjects(at:options:passingTest:)`](indexesofobjects(at_options_passingtest_)~d66ea2.md) — Returns the indexes, from a given set of indexes, of objects in the array that pass a test in a given block for a given set of enumeration options.
- [`index(of:inSortedRange:options:usingComparator:)`](index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the array using a given `NSComparator` block.
