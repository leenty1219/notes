---
title: "init(set:copyItems:)"
path: /documentation/foundation/nsset/init(set:copyitems:)
url: https://developer.apple.com/documentation/foundation/nsset/init(set:copyitems:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(set:copyItems:)

*Initializer*

Initializes a newly allocated set and adds to it members of another given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(set: Set<AnyHashable>, copyItems flag: Bool)
```

## Parameters

- `set`: A set containing objects to add to the new set.
- `flag`: If [`true`](../../swift/true.md), each object in `set` receives a [`copyWithZone:`](../../objectivec/nsobject-swift.class/copywithzone_~ba1423.md) message to create a copy of the object—objects must conform to the `NSCopying` protocol. In a managed memory environment, this is instead of the `retain` message the object would otherwise receive. The object copy is then added to the returned set.

  If [`false`](../../swift/false.md), then in a managed memory environment each object in `set` simply receives a `retain` message when it is added to the returned set.

## Return Value

An initialized set that contains the members of `set`. The returned set might be different than the original receiver.

## Discussion

After an immutable s has been initialized in this way, it cannot be modified.

The [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md) method performs a shallow copy. If you have a collection of arbitrary depth, passing [`true`](../../swift/true.md) for the `flag` parameter will perform an immutable copy of the first level below the surface. If you pass [`false`](../../swift/false.md) the mutability of the first level is unaffected. In either case, the mutability of all deeper levels is unaffected.

## See Also

### Initializing a Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(objects:count:)`](init(objects_count_)-7kift~e09a29.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(set:)`](init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.
- [`init()`](init().md) — Initializes a newly allocated set.
