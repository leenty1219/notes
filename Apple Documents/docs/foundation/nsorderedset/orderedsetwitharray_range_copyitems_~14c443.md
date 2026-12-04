---
title: "orderedSetWithArray:range:copyItems:"
path: /documentation/foundation/nsorderedset/orderedsetwitharray:range:copyitems:
url: https://developer.apple.com/documentation/foundation/nsorderedset/orderedsetwitharray:range:copyitems:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orderedSetWithArray:range:copyItems:

*Type Method*

Creates and returns a new ordered set for a specified range of objects in an array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) orderedSetWithArray:(NSArray<id> *) array range:(NSRange) range copyItems:(BOOL) flag;
```

## Parameters

- `array`: The array
- `range`: The range of the objects to add to the ordered set.
- `flag`: If [`true`](../../swift/true.md) the objects are copied to the ordered set; otherwise [`false`](../../swift/false.md).

## Return Value

A new ordered set containing a uniqued collection of the objects contained in the specified range of the array.

## See Also

### Related Documentation

- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated set with the objects that are contained in a given array, optionally copying the items.
- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(array:range:copyItems:)`](init(array_range_copyitems_)~a152db.md) — Initializes a newly allocated set with the objects that are contained in the specified range of an array, optionally copying the items.

### Creating an Ordered Set

- [`orderedSet`](orderedset.md) — Creates and returns an empty ordered set
- [`orderedSetWithArray:`](orderedsetwitharray_~e6f145.md) — Creates and returns a set containing a uniqued collection of the objects contained in a given array.
- [`orderedSetWithObject:`](orderedsetwithobject_~c19988.md) — Creates and returns a ordered set that contains a single given object.
- [`orderedSetWithObjects:`](orderedsetwithobjects_~a2b031.md) — Creates and returns a ordered set containing the objects in a given argument list.
- [`init(objects:count:)`](init(objects_count_)-3ny0m~7744e0.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`orderedSetWithOrderedSet:`](orderedsetwithorderedset_~0202b6.md) — Creates and returns an ordered set containing the objects from another ordered set.
- [`orderedSetWithOrderedSet:range:copyItems:`](orderedsetwithorderedset_range_copyitems_~0344f3.md) — Creates and returns a new ordered set for a specified range of objects in an ordered set.
- [`orderedSetWithSet:`](orderedsetwithset_~0b3830.md) — Creates and returns an ordered set with the contents of a set.
- [`orderedSetWithSet:copyItems:`](orderedsetwithset_copyitems_~2f47ee.md) — Creates and returns an ordered set with the contents of a set, optionally copying the items.
