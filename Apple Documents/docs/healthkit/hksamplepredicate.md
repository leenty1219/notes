---
title: "HKSamplePredicate"
path: /documentation/healthkit/hksamplepredicate
url: https://developer.apple.com/documentation/healthkit/hksamplepredicate
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKSamplePredicate

*Structure*

A predicate for queries that return a collection of matching sample objects.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct HKSamplePredicate<Sample> where Sample : HKSample
```

## Overview

The [`HKSamplePredicate`](hksamplepredicate.md) structure bundles an [`HKSampleType`](hksampletype.md) and an optional [`NSPredicate`](../foundation/nspredicate.md). The structure is generic. You can create it for any [`HKSampleType`](hksampletype.md) subclass, and it automatically sets the `Sample` type to the matching [`HKSampleType`](hksampletype.md) subtype. As a result, any query that you build using this structure returns properly typed results.

To create an [`HKSamplePredicate`](hksamplepredicate.md) instance, call one of its constructor methods.

```swift
let stepType = HKQuantityType(.stepCount)
let predicate = HKSamplePredicate.quantitySample(type: stepType)

let descriptor = HKSampleQueryDescriptor(
    predicates:[predicate],
    sortDescriptors: [],
    limit: 10)

// The results are an array of HKQuantitySample objects.
let results = try await descriptor.result(for: store)
```

## Topics

### Creating Sample Predicates

- [`audiogram(_:)`](hksamplepredicate/audiogram(__)~6cfb62.md) — Returns a sample predicate that matches audiogram samples.
- [`categorySample(type:predicate:)`](hksamplepredicate/categorysample(type_predicate_)~7ad610.md) — Returns a sample predicate that matches category samples.
- [`clinicalRecord(type:predicate:)`](hksamplepredicate/clinicalrecord(type_predicate_)~4b5f7a.md) — Returns a sample predicate that matches clinical record samples.
- [`correlation(type:predicate:)`](hksamplepredicate/correlation(type_predicate_)~40456e.md) — Returns a sample predicate that matches samples that contain correlated data.
- [`electrocardiogram(_:)`](hksamplepredicate/electrocardiogram(__)~5cffbf.md) — Returns a sample predicate that matches electrocardiogram samples.
- [`heartbeatSeries(_:)`](hksamplepredicate/heartbeatseries(__)~c045da.md) — Returns a sample predicate that matches heartbeat series samples.
- [`quantitySample(type:predicate:)`](hksamplepredicate/quantitysample(type_predicate_)~438973.md) — Returns a sample predicate that matches quantity samples.
- [`sample(type:predicate:)`](hksamplepredicate/sample(type_predicate_)~239200.md) — Returns a sample predicate that matches samples.
- [`visionPrescription(_:)`](hksamplepredicate/visionprescription(__)~8fa576.md) — Returns a predicate that matches prescription samples.
- [`workout(_:)`](hksamplepredicate/workout(__)~85ae88.md) — Returns a sample predicate that matches workout samples.
- [`workoutRoute(_:)`](hksamplepredicate/workoutroute(__)~ba577c.md) — Returns a sample predicate that matches samples containing workout route data.

### Accessing Sample Predicate Data

- [`nsPredicate`](hksamplepredicate/nspredicate.md) — An optional predicate that further restricts the results that the query returns.
- [`sampleType`](hksamplepredicate/sampletype.md) — The type of samples that the query returns.

### Type Methods

- [`gad7Assessment(_:)`](hksamplepredicate/gad7assessment(__)~cf2fd5.md)
- [`phq9Assessment(_:)`](hksamplepredicate/phq9assessment(__)~4e0e48.md)
- [`stateOfMind(_:)`](hksamplepredicate/stateofmind(__)~843943.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Swift concurrency support

- [Running Queries with Swift Concurrency](running-queries-with-swift-concurrency.md) — Use Swift concurrency to manage one-shot and long-running queries.
- [`HKAsyncQuery`](hkasyncquery.md) — A protocol that defines an asynchronous method for running queries.
- [`HKAsyncSequenceQuery`](hkasyncsequencequery.md) — A protocol that defines a method for running queries that returns results using an asynchronous sequence.
