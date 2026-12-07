---
title: "HKAsyncSequenceQuery"
path: /documentation/healthkit/hkasyncsequencequery
url: https://developer.apple.com/documentation/healthkit/hkasyncsequencequery
kind: protocol
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKAsyncSequenceQuery

*Protocol*

A protocol that defines a method for running queries that returns results using an asynchronous sequence.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
protocol HKAsyncSequenceQuery
```

## Mentioned in

- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md)

## Topics

### Running Queries

- [`Sequence`](hkasyncsequencequery/sequence.md)
- [`results(for:)`](hkasyncsequencequery/results(for_)~c031f0.md) — Initiates a query that returns its results using an asynchronous sequence.

## Relationships

### Conforming Types

- [`HKActivitySummaryQueryDescriptor`](hkactivitysummaryquerydescriptor.md) — A query interface that reads activity summaries using Swift concurrency.
- [`HKAnchoredObjectQueryDescriptor`](hkanchoredobjectquerydescriptor.md) — A query interface that runs anchored object queries using Swift concurrency.
- [`HKElectrocardiogramQueryDescriptor`](hkelectrocardiogramquerydescriptor.md) — A query interface that reads the underlying voltage measurements for an electrocardiogram sample using Swift concurrency.
- [`HKHeartbeatSeriesQueryDescriptor`](hkheartbeatseriesquerydescriptor.md) — A query interface that reads the heartbeat series data stored in a heartbeat sample using Swift concurrency.
- [`HKQuantitySeriesSampleQueryDescriptor`](hkquantityseriessamplequerydescriptor.md) — A query interface that reads the series data associated with quantity samples using Swift concurrency.
- [`HKStatisticsCollectionQueryDescriptor`](hkstatisticscollectionquerydescriptor.md) — A query descriptor that gathers a collection of statistics calculated over a series of fixed-length time intervals.
- [`HKWorkoutEffortRelationshipQueryDescriptor`](hkworkouteffortrelationshipquerydescriptor.md)
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.

## See Also

### Swift concurrency support

- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md) — Use Swift concurrency to manage one-shot and long-running queries.
- [`HKAsyncQuery`](hkasyncquery.md) — A protocol that defines an asynchronous method for running queries.
- [`HKSamplePredicate`](hksamplepredicate.md) — A predicate for queries that return a collection of matching sample objects.
