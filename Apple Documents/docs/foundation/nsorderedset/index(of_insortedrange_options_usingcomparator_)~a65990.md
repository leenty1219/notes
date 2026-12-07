---
title: "index(of:inSortedRange:options:usingComparator:)"
path: /documentation/foundation/nsorderedset/index(of:insortedrange:options:usingcomparator:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/index(of:insortedrange:options:usingcomparator:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# index(of:inSortedRange:options:usingComparator:)

*Instance Method*

Returns the index, within a specified range, of an object compared with elements in the ordered set using a given NSComparator block.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func index(of object: Any, inSortedRange range: NSRange, options opts: NSBinarySearchingOptions = [], usingComparator cmp: (Any, Any) -> ComparisonResult) -> Int
```

## Parameters

- `object`: An object for which to search in the ordered set.

  If this value is `nil`, throws an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md).
- `range`: The range within the array to search for `object`.

  If r exceeds the bounds of the ordered set (if the location plus length of the range is greater than the count of the ordered set), throws an [`rangeException`](../nsexceptionname/rangeexception.md).
- `opts`: Options for the search. For possible values, see [`NSBinarySearchingOptions`](../nsbinarysearchingoptions.md).
- `cmp`: A comparator block used to compare the object obj with elements in the ordered set.

  If this value is `NULL`, throws an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md).

## Return Value

If the [`insertionIndex`](../nsbinarysearchingoptions/insertionindex.md) option is not specified:

- If the `object` is found and neither [`firstEqual`](../nsbinarysearchingoptions/firstequal.md) nor [`lastEqual`](../nsbinarysearchingoptions/lastequal.md) is specified, returns the matching object’s index.
- If the [`firstEqual`](../nsbinarysearchingoptions/firstequal.md) or [`lastEqual`](../nsbinarysearchingoptions/lastequal.md) option is also specified, returns the index of equal objects.
- If the object is not found, returns `NSNotFound`.

If the [`insertionIndex`](../nsbinarysearchingoptions/insertionindex.md) option is specified, returns the index at which you should insert `obj` in order to maintain a sorted array:

- If the `object` is found and neither [`firstEqual`](../nsbinarysearchingoptions/firstequal.md) nor [`lastEqual`](../nsbinarysearchingoptions/lastequal.md) is specified, returns the matching object’s index.
- If the [`firstEqual`](../nsbinarysearchingoptions/firstequal.md) or  [`lastEqual`](../nsbinarysearchingoptions/lastequal.md) option is also specified, returns the index of the equal objects.
- If the object is not found, returns the index of the least greater object, or the index at the end of the array if the object is larger than all other elements.

## Discussion

The elements in the ordered set  must have already been sorted using the comparator `cmp`. If the ordered set is not sorted, the result is undefined.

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
- [`index(ofObjectAt:options:passingTest:)`](index(ofobjectat_options_passingtest_)~4abe6a.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`index(ofObjectPassingTest:)`](index(ofobjectpassingtest_)~5b8d75.md) — Returns the index of the object in the ordered set that passes a test in a given block.
- [`index(_:ofObjectPassingTest:)`](index(__ofobjectpassingtest_)~b81adc.md) — Returns the index of an object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`indexes(ofObjectsAt:options:passingTest:)`](indexes(ofobjectsat_options_passingtest_)~46089f.md) — Returns the index, from a given set of indexes, of the object in the ordered set that passes a test in a given block for a given set of enumeration options.
- [`indexes(ofObjectsPassingTest:)`](indexes(ofobjectspassingtest_)~0a8bd5.md) — Returns the index of the object in the ordered set that passes a test in a given block.
