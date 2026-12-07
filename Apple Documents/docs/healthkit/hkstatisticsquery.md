---
title: "HKStatisticsQuery"
path: /documentation/healthkit/hkstatisticsquery
url: https://developer.apple.com/documentation/healthkit/hkstatisticsquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKStatisticsQuery

*Class*

A query that performs statistical calculations over a set of matching quantity samples, and returns the results.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKStatisticsQuery
```

## Mentioned in

- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)
- [Executing Statistics Collection Queries](executing-statistics-collection-queries.md)

## Overview

Statistics queries calculate common statistics over the set of matching samples. You can use statistical queries to calculate the minimum, maximum, or average value of a set of discrete quantities, or use them to calculate the sum for cumulative quantities. For the complete list of possible calculations, see [`HKStatisticsOptions`](hkstatisticsoptions.md). For more information about the available quantity types and to learn whether they are discrete or cumulative values, see [Data types](data-types.md).

You can use statistics queries with quantity samples only. If you want to calculate statistics over workouts or correlation samples, you must perform the appropriate query and process the data yourself.

Statistics queries are immutable. Their properties are set when they are first created, and they can’t change.

## Topics

### Creating Statistics Queries

- [`init(quantityType:quantitySamplePredicate:options:completionHandler:)`](hkstatisticsquery/init(quantitytype_quantitysamplepredicate_options_completionhandler_)~99a80c.md) — Initializes a statistics query instance that performs the specified calculations over the matching samples in the HeathKit store.
- [Executing Statistical Queries](executing-statistical-queries.md) — Create and run statistical queries.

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

### Statistics

- [Executing Statistical Queries](executing-statistical-queries.md) — Create and run statistical queries.
- [Executing Statistics Collection Queries](executing-statistics-collection-queries.md) — Calculate statistical data for graphs and charts.
- [`HKStatisticsQueryDescriptor`](hkstatisticsquerydescriptor.md) — A query descriptor that calculates the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKStatisticsCollectionQueryDescriptor`](hkstatisticscollectionquerydescriptor.md) — A query descriptor that gathers a collection of statistics calculated over a series of fixed-length time intervals.
- [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) — A query that performs multiple statistics queries over a series of fixed-length time intervals.
- [`HKStatistics`](hkstatistics.md) — An object that represents the result of calculating the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKStatisticsCollection`](hkstatisticscollection.md) — An object that manages a collection of statistics, representing the results calculated over separate time intervals.
- [`HKStatisticsOptions`](hkstatisticsoptions.md) — Options for specifying the statistic to calculate.
