---
title: "Comparator"
path: /documentation/foundation/comparator
url: https://developer.apple.com/documentation/foundation/comparator
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Comparator

*Type Alias*

Defines the signature for a block object used for comparison operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias Comparator = (Any, Any) -> ComparisonResult
```

## Discussion

The arguments to the [Block object](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Block.html#//apple_ref/doc/uid/TP40008195-CH3) are two objects to compare. The block returns an [`ComparisonResult`](comparisonresult.md) value to denote the ordering of the two objects.

You use `NSComparator` blocks in comparison operations such as `NSArray`’s [`sortedArray(comparator:)`](nsarray/sortedarray(comparator_)~c50a34.md), for example:

```objc
NSArray *sortedArray = [array sortedArrayUsingComparator: ^(id obj1, id obj2) {
 
    if ([obj1 integerValue] > [obj2 integerValue]) {
        return (NSComparisonResult)NSOrderedDescending;
    }
 
    if ([obj1 integerValue] < [obj2 integerValue]) {
        return (NSComparisonResult)NSOrderedAscending;
    }
    return (NSComparisonResult)NSOrderedSame;
}];
```

## See Also

### Sorting

- [`sortedArrayHint`](nsarray/sortedarrayhint.md) — Analyzes the array and returns a “hint” that speeds the sorting of the array when the hint is supplied to [`sortedArray(_:context:hint:)`](nsarray/sortedarray(__context_hint_)~49123a.md).
- [`sortedArray(_:context:)`](nsarray/sortedarray(__context_)~f5b4d0.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(_:context:hint:)`](nsarray/sortedarray(__context_hint_)~49123a.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(using:)`](nsarray/sortedarray(using_)-82wi1~f5cfe5.md) — Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.
- [`sortedArray(using:)`](nsarray/sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.
- [`sortedArray(comparator:)`](nsarray/sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`sortedArray(options:usingComparator:)`](nsarray/sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
