---
title: "count"
path: /documentation/healthkit/hkseriessample/count
url: https://developer.apple.com/documentation/healthkit/hkseriessample/count
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# count

*Instance Property*

The number of items in the series.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var count: Int { get }
```

## Discussion

You can access the items in the series using the corresponding query. For example, to access route data, use a [`HKWorkoutRouteQuery`](../hkworkoutroutequery.md) object.
