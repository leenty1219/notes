---
title: "sortedArray(using:)"
path: /documentation/foundation/nsorderedset/sortedarray(using:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/sortedarray(using:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(using:)

*Instance Method*

Returns an array of the ordered set’s elements sorted as specified by a given array of sort descriptors.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(using sortDescriptors: [NSSortDescriptor]) -> [Any]
```

## Parameters

- `sortDescriptors`: An array of [`NSSortDescriptor`](../nssortdescriptor.md) objects.

## Return Value

An `NSArray` containing the ordered set’s elements sorted as specified by `sortDescriptors`.

## Discussion

The first descriptor specifies the primary key path to be used in sorting the ordered set’s elements. Any subsequent descriptors are used to further refine sorting of objects with duplicate values. See [`NSSortDescriptor`](../nssortdescriptor.md) for additional information.

## See Also

### Creating a Sorted Array

- [`sortedArray(comparator:)`](sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block
- [`sortedArray(options:usingComparator:)`](sortedarray(options_usingcomparator_)~2ec856.md) — Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.
