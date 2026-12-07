---
title: "stop(_:)"
path: /documentation/healthkit/hkhealthstore/stop(_:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/stop(_:)
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# stop(_:)

*Instance Method*

Stops a long-running query.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stop(_ query: HKQuery)
```

## Parameters

- `query`: Either an [`HKObserverQuery`](../hkobserverquery.md) instance or an [`HKStatisticsCollectionQuery`](../hkstatisticscollectionquery.md) instance.

## Mentioned in

- [Executing Observer Queries](../executing-observer-queries.md)
- [Reading route data](../reading-route-data.md)

## Discussion

Use this method on long-running queries only. Most queries automatically stop after they have gathered the requested data. Long-running queries continue to operate on a background thread, watching the HealthKit store for updates. You can cancel these queries by using this method.

## See Also

### Querying HealthKit data

- [`execute(_:)`](execute(__)~155e94.md) — Starts executing the provided query.
