---
title: "HKAsyncQuery"
path: /documentation/healthkit/hkasyncquery
url: https://developer.apple.com/documentation/healthkit/hkasyncquery
kind: protocol
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKAsyncQuery

*Protocol*

A protocol that defines an asynchronous method for running queries.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
protocol HKAsyncQuery
```

## Mentioned in

- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md)

## Topics

### Running Queries

- [`Output`](hkasyncquery/output.md)
- [`result(for:)`](hkasyncquery/result(for_)~851499.md) — Runs a one-shot query and asynchronously returns a snapshot of the current matching results.

## Relationships

### Conforming Types

- [`HKActivitySummaryQueryDescriptor`](hkactivitysummaryquerydescriptor.md) — A query interface that reads activity summaries using Swift concurrency.
- [`HKAnchoredObjectQueryDescriptor`](hkanchoredobjectquerydescriptor.md) — A query interface that runs anchored object queries using Swift concurrency.
- [`HKSampleQueryDescriptor`](hksamplequerydescriptor.md) — A query interface that reads samples using Swift concurrency.
- [`HKSourceQueryDescriptor`](hksourcequerydescriptor.md) — A query interface that uses Swift concurrency to read the apps and devices that produced the matching samples.
- [`HKStatisticsCollectionQueryDescriptor`](hkstatisticscollectionquerydescriptor.md) — A query descriptor that gathers a collection of statistics calculated over a series of fixed-length time intervals.
- [`HKStatisticsQueryDescriptor`](hkstatisticsquerydescriptor.md) — A query descriptor that calculates the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
- [`HKVerifiableClinicalRecordQueryDescriptor`](hkverifiableclinicalrecordquerydescriptor.md) — A query interface that provides one-time access to a SMART Health Card or EU Digital COVID Certificate using Swift concurrency.
- [`HKWorkoutEffortRelationshipQueryDescriptor`](hkworkouteffortrelationshipquerydescriptor.md)

## See Also

### Swift concurrency support

- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md) — Use Swift concurrency to manage one-shot and long-running queries.
- [`HKAsyncSequenceQuery`](hkasyncsequencequery.md) — A protocol that defines a method for running queries that returns results using an asynchronous sequence.
- [`HKSamplePredicate`](hksamplepredicate.md) — A predicate for queries that return a collection of matching sample objects.
