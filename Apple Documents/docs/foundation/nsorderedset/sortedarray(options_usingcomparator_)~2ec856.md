---
title: "sortedArray(options:usingComparator:)"
path: /documentation/foundation/nsorderedset/sortedarray(options:usingcomparator:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/sortedarray(options:usingcomparator:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(options:usingComparator:)

*Instance Method*

Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(options opts: NSSortOptions = [], usingComparator cmptr: (Any, Any) -> ComparisonResult) -> [Any]
```

## Parameters

- `opts`: A bitmask that specifies the options for the sort (whether it should be performed concurrently and whether it should be performed stably).
- `cmptr`: A comparator block.

## Return Value

An array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified `cmptr`.

## See Also

### Creating a Sorted Array

- [`sortedArray(using:)`](sortedarray(using_)~57e5f7.md) — Returns an array of the ordered set’s elements sorted as specified by a given array of sort descriptors.
- [`sortedArray(comparator:)`](sortedarray(comparator_)~c50a34.md) — Returns an array that lists the receiving ordered set’s elements in ascending order, as determined by the comparison method specified by a given `NSComparator` block
