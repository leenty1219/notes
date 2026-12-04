---
title: "sort(_:context:)"
path: /documentation/foundation/nsmutablearray/sort(_:context:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/sort(_:context:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sort(_:context:)

*Instance Method*

Sorts the receiver in ascending order as defined by the comparison function `compare`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sort(_ compare: (Any, Any, UnsafeMutableRawPointer?) -> Int, context: UnsafeMutableRawPointer?)
```

## Parameters

- `compare`: The comparison function to use to compare two elements at a time.

  The function’s parameters are two objects to compare and the context parameter, `context`. The function should return `NSOrderedAscending` if the first element is smaller than the second, `NSOrderedDescending` if the first element is larger than the second, and `NSOrderedSame` if the elements are equal.
- `context`: The context argument to be passed to the compare function.

## Discussion

This approach allows the comparison to be based on some outside parameter, such as whether character sorting is case sensitive or case insensitive.

## See Also

### Related Documentation

- [`sortedArray(_:context:)`](../nsarray/sortedarray(__context_)~f5b4d0.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.

### Rearranging Content

- [`exchangeObject(at:withObjectAt:)`](exchangeobject(at_withobjectat_)~725c0d.md) — Exchanges the objects in the array at given indexes.
- [`sort(using:)`](sort(using_)-4eh07~e5eb09.md) — Sorts the receiver using a given array of sort descriptors.
- [`sort(comparator:)`](sort(comparator_)~7a5f69.md) — Sorts the receiver in ascending order using the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(options:usingComparator:)`](sort(options_usingcomparator_)~704d33.md) — Sorts the receiver in ascending order using the specified options and the comparison method specified by a given [`Comparator`](../comparator.md) block.
- [`sort(using:)`](sort(using_)-537vs~522b26.md) — Sorts the receiver in ascending order, as determined by the comparison method specified by a given selector.
