---
title: "sortedArray(using:)"
path: /documentation/foundation/nsarray/sortedarray(using:)-82wi1
url: https://developer.apple.com/documentation/foundation/nsarray/sortedarray(using:)-82wi1
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(using:)

*Instance Method*

Returns a copy of the receiving array sorted as specified by a given array of sort descriptors.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(using sortDescriptors: [NSSortDescriptor]) -> [Any]
```

## Parameters

- `sortDescriptors`: An array of `NSSortDescriptor` objects.

## Return Value

A copy of the receiving array sorted as specified by `sortDescriptors`.

## Discussion

The first descriptor specifies the primary key path to be used in sorting the receiving array’s contents. Any subsequent descriptors are used to further refine sorting of objects with duplicate values. See [`NSSortDescriptor`](../nssortdescriptor.md) for additional information.

## See Also

### Sorting

- [`sortedArrayHint`](sortedarrayhint.md) — Analyzes the array and returns a “hint” that speeds the sorting of the array when the hint is supplied to [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md).
- [`sortedArray(_:context:)`](sortedarray(__context_)~f5b4d0.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(_:context:hint:)`](sortedarray(__context_hint_)~49123a.md) — Returns a new array that lists the receiving array’s elements in ascending order as defined by the comparison function `comparator`.
- [`sortedArray(using:)`](sortedarray(using_)-9nhh9~68e22d.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given selector.
- [`sortedArray(comparator:)`](sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`sortedArray(options:usingComparator:)`](sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving array’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
- [`Comparator`](../comparator.md) — Defines the signature for a block object used for comparison operations.
