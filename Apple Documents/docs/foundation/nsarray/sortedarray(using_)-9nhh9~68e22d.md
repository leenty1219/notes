---
title: "sortedArray(using:)"
path: /documentation/foundation/nsarray/sortedarray(using:)-9nhh9
url: https://developer.apple.com/documentation/foundation/nsarray/sortedarray(using:)-9nhh9
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(using:)

*Instance Method*

Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(using comparator: Selector) -> [Any]
```

## Parameters

- `comparator`: A selector that identifies the method to use to compare two elements at a time. The method should return `NSOrderedAscending` if the receiving array is smaller than the argument, `NSOrderedDescending` if the receiving array is larger than the argument, and `NSOrderedSame` if they are equal.

## Return Value

An array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by the selector `comparator`.

## Discussion

The new array contains references to the receiving array’s elements, not copies of them.

The `comparator` message is sent to each object in the array and has as its single argument another object in the array.

For example, an array of `NSString` objects can be sorted by using the [`caseInsensitiveCompare(_:)`](../nsstring/caseinsensitivecompare(__)~2b8a27.md) method declared in the `NSString` class. Assuming `anArray` exists, a sorted version of the array can be created in this way:

```objc
     NSArray *sortedArray =
         [anArray sortedArrayUsingSelector:@selector(caseInsensitiveCompare:)];
```

## See Also

### Sorting

- [`sortedArrayHint`](sortedarrayhint.md) — Analyzes the array and returns a “hint” that speeds the sorting of the array when the hint is supplied to [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md).
- [`sortedArray(_:context:)`](sortedarray(__context_)~f5b4d0.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(using:)`](sortedarray(using_)-82wi1~f5cfe5.md) — Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.
- [`sortedArray(comparator:)`](sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`sortedArray(options:usingComparator:)`](sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`Comparator`](../comparator.md) — Defines the signature for a block object used for comparison operations.
