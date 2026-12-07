---
title: "indexes(options:ofObjectsPassingTest:)"
path: /documentation/foundation/nsorderedset/indexes(options:ofobjectspassingtest:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/indexes(options:ofobjectspassingtest:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexes(options:ofObjectsPassingTest:)

*Instance Method*

Returns the index of an object in the ordered set that passes a test in a given block for a given set of enumeration options.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func indexes(options opts: NSEnumerationOptions = [], ofObjectsPassingTest predicate: (Any, Int, UnsafeMutablePointer<ObjCBool>) -> Bool) -> IndexSet
```

## Parameters

- `opts`: A bitmask that specifies the options for the enumeration (whether it should be performed concurrently and whether it should be performed in reverse order).
- `predicate`: The block to apply to elements in the ordered set.

  The block takes three arguments:

  - **obj**: The element in the ordered set.
- **Term**: The index of the element in the ordered set.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the set. The `stop` argument is an out-only argument. You should only ever set this value to [`true`](../../swift/true.md) within the block.

## Return Value

The index whose corresponding value in the ordered set passes the test specified by `predicate` and `opts`. If the `opts` bitmask specifies reverse order, then the last item that matches is returned. Otherwise, the index of the first matching object is returned. If no objects in the ordered set pass the test, returns `NSNotFound`.

## Discussion

By default, the enumeration starts with the first object and continues serially through the ordered set to the last object. You can specify [`concurrent`](../nsenumerationoptions/concurrent.md) and/or [`reverse`](../nsenumerationoptions/reverse.md) as enumeration options to modify this behavior.

> **Important**
>
>  If the block parameter or `s` is `nil`, this method raises an exception.

## See Also

### Accessing Set Members

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the ordered set.
- [`enumerateObjects(at:options:using:)`](enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the ordered set at the specified indexes.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given block using each object in the ordered set.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given block using each object in the set, using the specified enumeration options.
- [`firstObject`](firstobject.md) — The first object in the ordered set.
- [`lastObject`](lastobject.md) — The last object in the ordered set.
- [`object(at:)`](object(at_)~332492.md) — Returns the object at the specified index of the set.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object at the specified index of the set.
- [`objects(at:)`](objects(at_)~6cc4ef.md) — Returns the objects in the ordered set at the specified indexes.
- [`index(of:)`](index(of_)~d777b6.md) — Returns the index of the specified object.
- [`index(of:inSortedRange:options:usingComparator:)`](index(of_insortedrange_options_usingcomparator_)~a65990.md) — Returns the index, within a specified range, of an object compared with elements in the ordered set using a given NSComparator block.
- [`index(ofObjectAt:options:passingTest:)`](index(ofobjectat_options_passingtest_)~4abe6a.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`index(ofObjectPassingTest:)`](index(ofobjectpassingtest_)~5b8d75.md) — Returns the index of the object in the ordered set that passes a test in a given block.
- [`index(_:ofObjectPassingTest:)`](index(__ofobjectpassingtest_)~b81adc.md) — Returns the index of an object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`indexes(ofObjectsAt:options:passingTest:)`](indexes(ofobjectsat_options_passingtest_)~46089f.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
