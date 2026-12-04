---
title: "exchangeObject(at:withObjectAt:)"
path: /documentation/foundation/nsmutablearray/exchangeobject(at:withobjectat:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/exchangeobject(at:withobjectat:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# exchangeObject(at:withObjectAt:)

*Instance Method*

Exchanges the objects in the array at given indexes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func exchangeObject(at idx1: Int, withObjectAt idx2: Int)
```

## Parameters

- `idx1`: The index of the object with which to replace the object at index `idx2`.
- `idx2`: The index of the object with which to replace the object at index `idx1`.

## See Also

### Rearranging Content

- [`sort(using:)`](sort(using_)-4eh07~e5eb09.md) — Sorts the receiver using a given array of sort descriptors.
- [`sort(comparator:)`](sort(comparator_)~7a5f69.md) — Sorts the receiver in ascending order using the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the receiver in ascending order using the specified options and the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(_:context:)`](sort(__context_)~006471.md) — Sorts the receiver in ascending order as defined by the comparison function `compare`.
- [`sort(using:)`](sort(using_)-537vs~522b26.md) — Sorts the receiver in ascending order, as determined by the comparison method specified by a given selector.
