---
title: "sort(comparator:)"
path: /documentation/foundation/nsmutablearray/sort(comparator:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/sort(comparator:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sort(comparator:)

*Instance Method*

Sorts the receiver in ascending order using the comparison method specified by a given [`Comparator`](../comparator.md) block.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sort(comparator cmptr: (Any, Any) -> ComparisonResult)
```

## Parameters

- `cmptr`: A comparator block.

## See Also

### Related Documentation

- [`sortedArray(using:)`](../nsarray/sortedarray(using_)-82wi1~f5cfe5.md) — Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.

### Rearranging Content

- [`exchangeObject(at:withObjectAt:)`](exchangeobject(at_withobjectat_)~725c0d.md) — Exchanges the objects in the array at given indexes.
- [`sort(using:)`](sort(using_)-4eh07~e5eb09.md) — Sorts the receiver using a given array of sort descriptors.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the receiver in ascending order using the specified options and the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(_:context:)`](sort(__context_)~006471.md) — Sorts the receiver in ascending order as defined by the comparison function `compare`.
- [`sort(using:)`](sort(using_)-537vs~522b26.md) — Sorts the receiver in ascending order, as determined by the comparison method specified by a given selector.
