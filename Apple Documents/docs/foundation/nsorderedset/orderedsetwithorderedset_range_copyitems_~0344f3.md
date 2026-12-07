---
title: "orderedSetWithOrderedSet:range:copyItems:"
path: /documentation/foundation/nsorderedset/orderedsetwithorderedset:range:copyitems:
url: https://developer.apple.com/documentation/foundation/nsorderedset/orderedsetwithorderedset:range:copyitems:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orderedSetWithOrderedSet:range:copyItems:

*Type Method*

Creates and returns a new ordered set for a specified range of objects in an ordered set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) orderedSetWithOrderedSet:(NSOrderedSet<id> *) set range:(NSRange) range copyItems:(BOOL) flag;
```

## Parameters

- `set`: An ordered set.
- `range`: The range of objects in `set` to add to the ordered set.
- `flag`: If [`true`](../../swift/true.md) the objects are copied to the ordered set; otherwise [`false`](../../swift/false.md).

## Return Value

A new ordered set containing a uniqued collection of the objects contained in the specified range of the ordered set.

## See Also

### Related Documentation

- [`init(orderedSet:copyItems:)`](init(orderedset_copyitems_)~d4fe74.md) — Initializes a new ordered set with the contents of a set, optionally copying the items.
- [`init(orderedSet:range:copyItems:)`](init(orderedset_range_copyitems_)~6d937d.md) — Initializes a new ordered set with the contents of an ordered set, optionally copying the items.
- [`init(orderedSet:)`](init(orderedset_)~3dc903.md) — Initializes a new ordered set with the contents of a set.

### Creating an Ordered Set

- [`orderedSet`](orderedset.md) — Creates and returns an empty ordered set
- [`orderedSetWithArray:`](orderedsetwitharray_~e6f145.md) — Creates and returns a set containing a uniqued collection of the objects contained in a given array.
- [`orderedSetWithArray:range:copyItems:`](orderedsetwitharray_range_copyitems_~14c443.md) — Creates and returns a new ordered set for a specified range of objects in an array.
- [`orderedSetWithObject:`](orderedsetwithobject_~c19988.md) — Creates and returns a ordered set that contains a single given object.
- [`orderedSetWithObjects:`](orderedsetwithobjects_~a2b031.md) — Creates and returns a ordered set containing the objects in a given argument list.
- [`init(objects:count:)`](init(objects_count_)-3ny0m~7744e0.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`orderedSetWithOrderedSet:`](orderedsetwithorderedset_~0202b6.md) — Creates and returns an ordered set containing the objects from another ordered set.
- [`orderedSetWithSet:`](orderedsetwithset_~0b3830.md) — Creates and returns an ordered set with the contents of a set.
- [`orderedSetWithSet:copyItems:`](orderedsetwithset_copyitems_~2f47ee.md) — Creates and returns an ordered set with the contents of a set, optionally copying the items.
