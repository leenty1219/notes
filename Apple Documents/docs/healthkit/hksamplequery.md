---
title: "HKSampleQuery"
path: /documentation/healthkit/hksamplequery
url: https://developer.apple.com/documentation/healthkit/hksamplequery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKSampleQuery

*Class*

A general query that returns a snapshot of all the matching samples currently saved in the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKSampleQuery
```

## Mentioned in

- [Executing Observer Queries](executing-observer-queries.md)

## Overview

You can use sample queries to search for any concrete subclasses of the [`HKSample`](hksample.md) class, including [`HKCategorySample`](hkcategorysample.md), [`HKCorrelation`](hkcorrelation.md), [`HKQuantitySample`](hkquantitysample.md), and [`HKWorkout`](hkworkout.md) objects.

The sample query returns sample objects that match the provided type and predicate. You can provide a sort order for the returned samples, or limit the number of samples returned. Other query classes can be used to perform more specialized searches and calculations. For more information, see [`HKQuery`](hkquery.md).

Sample queries are immutable: The query’s properties are set when the query is first created, and they can’t change.

> **Note**
>
>  As with many HealthKit classes, don’t subclass the [`HKSampleQuery`](hksamplequery.md) class.

## Topics

### Creating Sample Queries

- [Executing Sample Queries](executing-sample-queries.md) — Create, run, and sort sample queries.
- [`init(sampleType:predicate:limit:sortDescriptors:resultsHandler:)`](hksamplequery/init(sampletype_predicate_limit_sortdescriptors_resultshandler_)~5529a0.md) — Instantiates and returns a sample query.
- [`init(queryDescriptors:limit:resultsHandler:)`](hksamplequery/init(querydescriptors_limit_resultshandler_)~db9ea7.md) — Creates a query for samples that match any of the descriptors you provided.
- [`init(queryDescriptors:limit:sortDescriptors:resultsHandler:)`](hksamplequery/init(querydescriptors_limit_sortdescriptors_resultshandler_)~5b7895.md) — Creates a query for samples that match any of the query descriptors you provided, sorted by the sort descriptors you provided.
- [`HKObjectQueryNoLimit`](hkobjectquerynolimit.md) — A value indicating that the query returns all the matching samples in the HealthKit store.
- [HealthKit sort descriptors](healthkit-sort-descriptors.md) — Identifiers for sorting results.

### Getting Property Data

- [`limit`](hksamplequery/limit.md) — The maximum number of samples that this query returns.
- [`sortDescriptors`](hksamplequery/sortdescriptors.md) — The sort descriptors that specify the order of the results returned by this query.

### Setting Limits

- [`HKObjectQueryNoLimit`](hkobjectquerynolimit.md) — A value indicating that the query returns all the matching samples in the HealthKit store.

## Relationships

### Inherits From

- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Basic queries

- [`HKSampleQueryDescriptor`](hksamplequerydescriptor.md) — A query interface that reads samples using Swift concurrency.
- [`HKCorrelationQuery`](hkcorrelationquery.md) — A query that performs complex searches based on the correlation’s contents, and returns a snapshot of all matching samples.
- [`HKQueryDescriptor`](hkquerydescriptor.md) — A descriptor that specifies a set of samples based on the data type and a predicate.
- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.
