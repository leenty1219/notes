---
title: "contains(_:)"
path: /documentation/foundation/nsorderedset/contains(_:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/contains(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given object is present in the ordered set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ object: Any) -> Bool
```

## Parameters

- `object`: The object for which to test membership of the ordered set.

## Return Value

YES if `object` is present in the set, otherwise [`false`](../../swift/false.md).

## See Also

### Accessing Set Members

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
- [`indexes(ofObjectsPassingTest:)`](indexes(ofobjectspassingtest_)~0a8bd5.md) — Returns the index of the object in the ordered set that passes a test in a given block.
