---
title: "sortedArray(_:context:)"
path: /documentation/foundation/nsarray/sortedarray(_:context:)
url: https://developer.apple.com/documentation/foundation/nsarray/sortedarray(_:context:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(_:context:)

*Instance Method*

Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(_ comparator: (Any, Any, UnsafeMutableRawPointer?) -> Int, context: UnsafeMutableRawPointer?) -> [Any]
```

## Discussion

The new array contains references to the receiving array’s elements, not copies of them.

The comparison function is used to compare two elements at a time and should return `NSOrderedAscending` if the first element is smaller than the second, `NSOrderedDescending` if the first element is larger than the second, and `NSOrderedSame` if the elements are equal. Each time the comparison function is called, it’s passed `context` as its third argument. This allows the comparison to be based on some outside parameter, such as whether character sorting is case-sensitive or case-insensitive.

Given `anArray` (an array of `NSNumber` objects) and a comparison function of this type:

```objc
NSInteger intSort(id num1, id num2, void *context)
{
    int v1 = [num1 intValue];
    int v2 = [num2 intValue];
    if (v1 < v2)
        return NSOrderedAscending;
    else if (v1 > v2)
        return NSOrderedDescending;
    else
        return NSOrderedSame;
}
```

A sorted version of `anArray` is created in this way:

```objc
NSArray *sortedArray; sortedArray = [anArray sortedArrayUsingFunction:intSort context:NULL];
```

## See Also

### Sorting

- [`sortedArrayHint`](sortedarrayhint.md) — Analyzes the array and returns a “hint” that speeds the sorting of the array when the hint is supplied to [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md).
- [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(using:)`](sortedarray(using_)-82wi1~f5cfe5.md) — Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.
- [`sortedArray(using:)`](sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.
- [`sortedArray(comparator:)`](sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`sortedArray(options:usingComparator:)`](sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`Comparator`](../comparator.md) — Defines the signature for a block object used for comparison operations.
