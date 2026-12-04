---
title: "init(objects:count:)"
path: /documentation/foundation/nsset/init(objects:count:)-7kift
url: https://developer.apple.com/documentation/foundation/nsset/init(objects:count:)-7kift
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(objects:count:)

*Initializer*

Initializes a newly allocated set with a specified number of objects from a given C array of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(objects: UnsafePointer<AnyObject>?, count cnt: Int)
```

## Parameters

- `objects`: A C array of objects to add to the new set. If the same object appears more than once in `objects`, it is added only once to the returned set. Each object receives a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message as it is added to the set.
- `cnt`: The number of objects from `objects` to add to the new set.

## Return Value

An initialized set containing `cnt` objects from the list of objects specified by `objects`. The returned set might be different than the original receiver.

## Discussion

This method is a designated initializer for `NSSet`.

## See Also

### Related Documentation

- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.

### Initializing a Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(set:)`](init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a newly allocated set and adds to it members of another given set.
- [`init()`](init().md) — Initializes a newly allocated set.
