---
title: "statisticsUpdateHandler"
path: /documentation/healthkit/hkstatisticscollectionquery/statisticsupdatehandler
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquery/statisticsupdatehandler
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# statisticsUpdateHandler

*Instance Property*

The results handler for monitoring updates to the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var statisticsUpdateHandler: (@Sendable (HKStatisticsCollectionQuery, HKStatistics?, HKStatisticsCollection?, (any Error)?) -> Void)? { get set }
```

## Discussion

If this property is set to `nil`, the statistics collection query will automatically stop as soon as it has finished calculating the initial results. If this property is not `nil`, the query behaves similarly to the observer query. It continues to run, monitoring the HealthKit store. If any new, matching samples are saved to the store—or if any of the existing matching samples are deleted from the store—the query executes the update handler on a background queue.

## See Also

### Getting and Setting Results Handlers

- [`initialResultsHandler`](initialresultshandler.md) — The results handler for the query’s initial results.
