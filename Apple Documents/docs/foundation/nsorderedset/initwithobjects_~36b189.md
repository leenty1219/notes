---
title: "initWithObjects:"
path: /documentation/foundation/nsorderedset/initwithobjects:
url: https://developer.apple.com/documentation/foundation/nsorderedset/initwithobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# initWithObjects:

*Instance Method*

Initializes a newly allocated set with members taken from the specified list of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (instancetype) initWithObjects:(ObjectType) firstObj;
```

## Parameters

- `firstObj`: The first object to add to the new set.

## Return Value

An initialized ordered set containing the objects specified in the parameter list. The returned set might be different than the original receiver.

## Discussion

To add additional objects to the new ordered set, pass comma-separated list of trailing variadic arguments, ending with `nil`,

```
If the same object appears more than once in the list, it is represented only once in the returned ordered set. 
```

## See Also

### Related Documentation

- [`orderedSetWithObjects:`](orderedsetwithobjects_~a2b031.md) — Creates and returns a ordered set containing the objects in a given argument list.
- [`orderedSetWithObject:`](orderedsetwithobject_~c19988.md) — Creates and returns a ordered set that contains a single given object.

### Initializing an Ordered Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated set with the objects that are contained in a given array, optionally copying the items.
- [`init(array:range:copyItems:)`](init(array_range_copyitems_)~a152db.md) — Initializes a newly allocated set with the objects that are contained in the specified range of an array, optionally copying the items.
- [`init(object:)`](init(object_)~3d51e2.md) — Initializes a new ordered set with the object.
- [`init(objects:count:)`](init(objects_count_)-2ai32~6fe50a.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(orderedSet:)`](init(orderedset_)~3dc903.md) — Initializes a new ordered set with the contents of a set.
- [`init(orderedSet:copyItems:)`](init(orderedset_copyitems_)~d4fe74.md) — Initializes a new ordered set with the contents of a set, optionally copying the items.
- [`init(orderedSet:range:copyItems:)`](init(orderedset_range_copyitems_)~6d937d.md) — Initializes a new ordered set with the contents of an ordered set, optionally copying the items.
- [`init(set:)`](init(set_)~4a6c6e.md) — Initializes a new ordered set with the contents of a set.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a new ordered set with the contents of a set, optionally copying the objects in the set.
- [`init()`](init().md) — Initializes a newly allocated ordered set.
