---
title: "setWithCapacity:"
path: /documentation/foundation/nsmutableset/setwithcapacity:
url: https://developer.apple.com/documentation/foundation/nsmutableset/setwithcapacity:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setWithCapacity:

*Type Method*

Creates and returns a mutable set with a given initial capacity.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) setWithCapacity:(NSUInteger) numItems;
```

## Parameters

- `numItems`: The initial capacity of the new set.

## Return Value

A mutable set with initial capacity to hold `numItems` members.

## Discussion

Mutable sets allocate additional memory as needed, so `numItems` simply establishes the object’s initial capacity.

## See Also

### Related Documentation

- [`set`](../nsset/set.md) — Creates and returns an empty set.
- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)
- [`init(objects:count:)`](../nsset/init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.

### Creating a mutable set

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an initialized mutable set with a given initial capacity.
- [`init()`](init().md) — Initializes a newly allocated set.
