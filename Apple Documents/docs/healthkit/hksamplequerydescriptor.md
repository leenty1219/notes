---
title: "HKSampleQueryDescriptor"
path: /documentation/healthkit/hksamplequerydescriptor
url: https://developer.apple.com/documentation/healthkit/hksamplequerydescriptor
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKSampleQueryDescriptor

*Structure*

A query interface that reads samples using Swift concurrency.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct HKSampleQueryDescriptor<Sample> where Sample : HKSample
```

## Mentioned in

- [Reading data from HealthKit](reading-data-from-healthkit.md)
- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md)

## Overview

Use [`HKSampleQueryDescriptor`](hksamplequerydescriptor.md) to run a general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.

```swift
// Define the type.
let stepType = HKQuantityType(.stepCount)

// Create the descriptor.
let descriptor = HKSampleQueryDescriptor(
    predicates:[.quantitySample(type: stepType)],
    sortDescriptors: [SortDescriptor(\.endDate, order: .reverse)],
    limit: 10)

// Launch the query and wait for the results.
// The system automatically sets results to [HKQuantitySample].
let results = try await descriptor.result(for: store)

for result in results {
    // Process the results here.
}
```

When you call the descriptor’s [`result(for:)`](hksamplequerydescriptor/result(for_)~851499.md) method, it creates and executes an [`HKSampleQuery`](hksamplequery.md) in the background, passing the results from the query’s `resultsHandler` as its return value.

## Topics

### Creating Query Descriptors

- [`init(predicates:sortDescriptors:limit:)`](hksamplequerydescriptor/init(predicates_sortdescriptors_limit_)~12e915.md) — Creates a sample query descriptor.

### Running Queries

- [`result(for:)`](hksamplequerydescriptor/result(for_)~851499.md) — Runs a one-shot query and asynchronously returns a snapshot of the current matching results.

### Accessing Query Properties

- [`limit`](hksamplequerydescriptor/limit.md) — The maximum number of samples that the query returns.
- [`predicates`](hksamplequerydescriptor/predicates.md) — An array of sample predicates that define the type of data that the query returns.
- [`sortDescriptors`](hksamplequerydescriptor/sortdescriptors.md) — An array that specifies the order of the results that the query returns.

### Default Implementations

- [HKAsyncQuery Implementations](hksamplequerydescriptor/hkasyncquery-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HKAsyncQuery`](hkasyncquery.md) — A protocol that defines an asynchronous method for running queries.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Basic queries

- [`HKSampleQuery`](hksamplequery.md) — A general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.
- [`HKCorrelationQuery`](hkcorrelationquery.md) — A query that performs complex searches based on the correlation’s contents, and returns a snapshot of all matching samples.
- [`HKQueryDescriptor`](hkquerydescriptor.md) — A descriptor that specifies a set of samples based on the data type and a predicate.
- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.
