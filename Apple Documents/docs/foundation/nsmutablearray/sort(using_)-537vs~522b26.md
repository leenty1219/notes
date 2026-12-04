---
title: "sort(using:)"
path: /documentation/foundation/nsmutablearray/sort(using:)-537vs
url: https://developer.apple.com/documentation/foundation/nsmutablearray/sort(using:)-537vs
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sort(using:)

*Instance Method*

Sorts the receiver in ascending order, as determined by the comparison method specified by a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sort(using comparator: Selector)
```

## Parameters

- `comparator`: A selector that specifies the comparison method to use to compare elements in the array.

  The `comparator` message is sent to each object in the array and has as its single argument another object in the array. The `comparator` method should return `NSOrderedAscending` if the array is smaller than the argument, `NSOrderedDescending` if the array is larger than the argument, and `NSOrderedSame` if they are equal.

## See Also

### Related Documentation

- [`sortedArray(using:)`](../nsarray/sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.

### Rearranging Content

- [`exchangeObject(at:withObjectAt:)`](exchangeobject(at_withobjectat_)~725c0d.md) — Exchanges the objects in the array at given indexes.
- [`sort(using:)`](sort(using_)-4eh07~e5eb09.md) — Sorts the receiver using a given array of sort descriptors.
- [`sort(comparator:)`](sort(comparator_)~7a5f69.md) — Sorts the receiver in ascending order using the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the receiver in ascending order using the specified options and the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(_:context:)`](sort(__context_)~006471.md) — Sorts the receiver in ascending order as defined by the comparison function `compare`.
