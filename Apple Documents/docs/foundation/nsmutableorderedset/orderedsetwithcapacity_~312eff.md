---
title: "orderedSetWithCapacity:"
path: /documentation/foundation/nsmutableorderedset/orderedsetwithcapacity:
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/orderedsetwithcapacity:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orderedSetWithCapacity:

*Type Method*

Creates and returns an mutable ordered set with a given initial capacity.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) orderedSetWithCapacity:(NSUInteger) numItems;
```

## Parameters

- `numItems`: The initial capacity of the new ordered set.

## Return Value

A mutable ordered set with initial capacity to hold `numItems` members.

## Discussion

Mutable ordered sets allocate additional memory as needed, so `numItems` simply establishes the set’s initial capacity.

## See Also

### Creating a Mutable Ordered Set

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Returns an initialized mutable ordered set with a given initial capacity.
- [`init()`](init().md) — Initializes a newly allocated mutable ordered set.
