---
title: "HKStatisticsCollectionQuery"
path: /documentation/healthkit/hkstatisticscollectionquery
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKStatisticsCollectionQuery

*Class*

A query that performs multiple statistics queries over a series of fixed-length time intervals.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKStatisticsCollectionQuery
```

## Mentioned in

- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)
- [Executing Statistics Collection Queries](executing-statistics-collection-queries.md)

## Overview

Statistics collection queries are often used to produce data for graphs and charts. For example, you might create a statistics collection query that calculates the total number of steps for each day or the average heart rate for each hour. Like observer queries, collection queries can also act as long-running queries, receiving updates when the HealthKit store’s content changes.

> **Important**
>
>  You can only use statistics collection queries with quantity samples. If you want to calculate statistics over workouts or correlation samples, you must perform the appropriate query and process the data yourself.

Statistics collection queries are mostly immutable. You can assign the query’s [`initialResultsHandler`](hkstatisticscollectionquery/initialresultshandler.md) and [`statisticsUpdateHandler`](hkstatisticscollectionquery/statisticsupdatehandler.md) properties after instantiating the object. You must set all other properties when you instantiate the object, and they can’t change.

For more information about statistics queries, see [`HKStatisticsQuery`](hkstatisticsquery.md).

## Topics

### Creating Statistics Collection Objects

- [Executing Statistics Collection Queries](executing-statistics-collection-queries.md) — Calculate statistical data for graphs and charts.
- [`init(quantityType:quantitySamplePredicate:options:anchorDate:intervalComponents:)`](hkstatisticscollectionquery/init(quantitytype_quantitysamplepredicate_options_anchordate_intervalcomponents_)~b34c7b.md) — Initializes a statistics collection query to perform the specified calculations over a set of time intervals.

### Getting and Setting Results Handlers

- [`initialResultsHandler`](hkstatisticscollectionquery/initialresultshandler.md) — The results handler for the query’s initial results.
- [`statisticsUpdateHandler`](hkstatisticscollectionquery/statisticsupdatehandler.md) — The results handler for monitoring updates to the HealthKit store.

### Getting Property Data

- [`anchorDate`](hkstatisticscollectionquery/anchordate.md) — The anchor date for the collection’s time intervals.
- [`intervalComponents`](hkstatisticscollectionquery/intervalcomponents.md) — The date components that define the time interval for each statistics object in the collection.
- [`options`](hkstatisticscollectionquery/options.md) — A list of options that define the type of statistical calculations performed and the way in which data from multiple sources are merged.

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
- [`HKStatisticsQuery`](hkstatisticsquery.md) — A query that performs statistical calculations over a set of matching quantity samples, and returns the results.
- [`HKStatisticsCollectionQueryDescriptor`](hkstatisticscollectionquerydescriptor.md) — A query descriptor that gathers a collection of statistics calculated over a series of fixed-length time intervals.
- [`HKStatistics`](hkstatistics.md) — An object that represents the result of calculating the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKStatisticsCollection`](hkstatisticscollection.md) — An object that manages a collection of statistics, representing the results calculated over separate time intervals.
- [`HKStatisticsOptions`](hkstatisticsoptions.md) — Options for specifying the statistic to calculate.
