---
title: "initialResultsHandler"
path: /documentation/healthkit/hkstatisticscollectionquery/initialresultshandler
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquery/initialresultshandler
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# initialResultsHandler

*Instance Property*

The results handler for the query’s initial results.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var initialResultsHandler: (@Sendable (HKStatisticsCollectionQuery, HKStatisticsCollection?, (any Error)?) -> Void)? { get set }
```

## Discussion

If this property is not set to `nil`, the query executes the results handler on a background queue after it has finished calculating the statistics for all matching samples currently stored in HealthKit.

## See Also

### Getting and Setting Results Handlers

- [`statisticsUpdateHandler`](statisticsupdatehandler.md) — The results handler for monitoring updates to the HealthKit store.
