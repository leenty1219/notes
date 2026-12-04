---
title: "init(capacity:)"
path: /documentation/foundation/nscountedset/init(capacity:)
url: https://developer.apple.com/documentation/foundation/nscountedset/init(capacity:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(capacity:)

*Initializer*

Returns a counted set object initialized with enough memory to hold a given number of objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(capacity numItems: Int)
```

## Parameters

- `numItems`: The initial capacity of the new counted set.

## Return Value

A counted set object initialized with enough memory to hold `numItems` objects

## Discussion

The method is the designated initializer for [`NSCountedSet`](../nscountedset.md).

Note that the capacity is simply a hint to help initial memory allocation—the initial count of the object is `0`, and the set still grows and shrinks as you add and remove objects. The hint is typically useful if the set will become large.

## See Also

### Related Documentation

- [`init(capacity:)`](../nsmutableset/init(capacity_)~5a10cc.md) — Returns an initialized mutable set with a given initial capacity.

### Initializing a Counted Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Returns a counted set object initialized with the contents of a given array.
- [`init(set:)`](init(set_)~4a6c6e.md) — Returns a counted set object initialized with the contents of a given set.
