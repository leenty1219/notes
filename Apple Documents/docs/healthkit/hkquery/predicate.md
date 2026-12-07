---
title: "predicate"
path: /documentation/healthkit/hkquery/predicate
url: https://developer.apple.com/documentation/healthkit/hkquery/predicate
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# predicate

*Instance Property*

A predicate used to filter the objects returned from the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var predicate: NSPredicate? { get }
```

## Discussion

If the predicate is `nil`, the query does not filter its results. Instead, it returns all the objects matching the query’s other parameters.

## See Also

### Accessing properties

- [`objectType`](objecttype.md) — The type of objects being queried.
- [`sampleType`](sampletype.md) — The type of objects being queried. *(deprecated)*
