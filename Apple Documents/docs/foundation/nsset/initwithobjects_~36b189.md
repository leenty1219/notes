---
title: "initWithObjects:"
path: /documentation/foundation/nsset/initwithobjects:
url: https://developer.apple.com/documentation/foundation/nsset/initwithobjects:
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

An initialized set containing the objects specified in the parameter list. The returned set might be different than the original receiver.

## Discussion

To add additional objects to the new set, pass a comma-separated list of trailing variadic arguments, ending with `nil`.  If the same object appears more than once in the list of objects, it is added only once to the returned set. Each object receives a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message as it is added to the set.

## See Also

### Related Documentation

- [`setWithObjects:`](setwithobjects_~55c468.md) — Creates and returns a set containing the objects in a given argument list.

### Initializing a Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(objects:count:)`](init(objects_count_)-7kift~e09a29.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(set:)`](init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a newly allocated set and adds to it members of another given set.
- [`init()`](init().md) — Initializes a newly allocated set.
