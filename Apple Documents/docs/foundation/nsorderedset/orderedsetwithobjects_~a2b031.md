---
title: "orderedSetWithObjects:"
path: /documentation/foundation/nsorderedset/orderedsetwithobjects:
url: https://developer.apple.com/documentation/foundation/nsorderedset/orderedsetwithobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orderedSetWithObjects:

*Type Method*

Creates and returns a ordered set containing the objects in a given argument list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) orderedSetWithObjects:(ObjectType) firstObj;
```

## Parameters

- `firstObj`: The first object to add to the new set.

  If the same object appears more than once in the list of objects, it is added only once to the returned set. The objects are added to the ordered set in the order that they are listed.

## Return Value

A new ordered set containing the objects in the argument list.

## Discussion

To add additional objects to the new set, pass a comma-separated list of trailing variadic arguments, ending with `nil`.

## See Also

### Related Documentation

- [`init(orderedSet:copyItems:)`](init(orderedset_copyitems_)~d4fe74.md) — Initializes a new ordered set with the contents of a set, optionally copying the items.
- [`init(orderedSet:)`](init(orderedset_)~3dc903.md) — Initializes a new ordered set with the contents of a set.

### Creating an Ordered Set

- [`orderedSet`](orderedset.md) — Creates and returns an empty ordered set
- [`orderedSetWithArray:`](orderedsetwitharray_~e6f145.md) — Creates and returns a set containing a uniqued collection of the objects contained in a given array.
- [`orderedSetWithArray:range:copyItems:`](orderedsetwitharray_range_copyitems_~14c443.md) — Creates and returns a new ordered set for a specified range of objects in an array.
- [`orderedSetWithObject:`](orderedsetwithobject_~c19988.md) — Creates and returns a ordered set that contains a single given object.
- [`init(objects:count:)`](init(objects_count_)-3ny0m~7744e0.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`orderedSetWithOrderedSet:`](orderedsetwithorderedset_~0202b6.md) — Creates and returns an ordered set containing the objects from another ordered set.
- [`orderedSetWithOrderedSet:range:copyItems:`](orderedsetwithorderedset_range_copyitems_~0344f3.md) — Creates and returns a new ordered set for a specified range of objects in an ordered set.
- [`orderedSetWithSet:`](orderedsetwithset_~0b3830.md) — Creates and returns an ordered set with the contents of a set.
- [`orderedSetWithSet:copyItems:`](orderedsetwithset_copyitems_~2f47ee.md) — Creates and returns an ordered set with the contents of a set, optionally copying the items.
