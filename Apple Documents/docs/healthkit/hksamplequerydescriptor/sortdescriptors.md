---
title: "sortDescriptors"
path: /documentation/healthkit/hksamplequerydescriptor/sortdescriptors
url: https://developer.apple.com/documentation/healthkit/hksamplequerydescriptor/sortdescriptors
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# sortDescriptors

*Instance Property*

An array that specifies the order of the results that the query returns.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
var sortDescriptors: [SortDescriptor<Sample>]
```

## Discussion

The system applies the sort descriptors in order. The later descriptors sort any items that the earlier sort descriptors considered equal. If you don’t need the results in a specific order, pass an empty array.

## See Also

### Accessing Query Properties

- [`limit`](limit.md) — The maximum number of samples that the query returns.
- [`predicates`](predicates.md) — An array of sample predicates that define the type of data that the query returns.
