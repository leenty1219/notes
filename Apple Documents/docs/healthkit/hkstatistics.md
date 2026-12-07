---
title: "HKStatistics"
path: /documentation/healthkit/hkstatistics
url: https://developer.apple.com/documentation/healthkit/hkstatistics
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKStatistics

*Class*

An object that represents the result of calculating the minimum, maximum, average, or sum over a set of samples from the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKStatistics
```

## Overview

HealthKit creates statistic objects using either a statistics query or a statistics collection query. For the statistics query, it performs the specified calculations over all the samples that match the query. For the statistics collection query, it partitions the matching samples into a set of time intervals and performs the calculations over each interval separately.

By default, these queries automatically merge the data from all of your data sources before performing the calculations. If you want to merge the data yourself, you can set the [`separateBySource`](hkstatisticsoptions/separatebysource.md) option. You can then request the statistical data for each source separately.

When requesting data from a statistics object, your request must match the options you used when creating the query. For example, if you create a query using the [`discreteAverage`](hkstatisticsoptions/discreteaverage.md) option, you must access the results using the [`averageQuantity()`](hkstatistics/averagequantity().md) method.

For more information on calculating statistical data, see [`HKStatisticsQuery`](hkstatisticsquery.md) Class Reference. To calculate the statistics over a series of time intervals, see the [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) Class Reference.

## Topics

### Getting Property Data

- [`startDate`](hkstatistics/startdate.md) — The start of the time period included in these statistics.
- [`endDate`](hkstatistics/enddate.md) — The end of the time period included in these statistics.
- [`quantityType`](hkstatistics/quantitytype.md) — The quantity type of the samples used to calculate these statistics.
- [`sources`](hkstatistics/sources.md) — An array containing all the sources contributing to these statistics.

### Getting Statistics Data

- [`averageQuantity()`](hkstatistics/averagequantity().md) — Returns the average value from all the samples that match the query.
- [`averageQuantity(for:)`](hkstatistics/averagequantity(for_)~8785fa.md) — Returns the average value from all the samples that match the query and that were created by the specified source.
- [`maximumQuantity()`](hkstatistics/maximumquantity().md) — Returns the maximum value from all the samples that match the query.
- [`maximumQuantity(for:)`](hkstatistics/maximumquantity(for_)~5ad7c2.md) — Returns the maximum value from all the samples that match the query and that were created by the specified source.
- [`minimumQuantity()`](hkstatistics/minimumquantity().md) — Returns the minimum value from all the samples that match the query.
- [`minimumQuantity(for:)`](hkstatistics/minimumquantity(for_)~28b332.md) — Returns the minimum value from all the samples that match the query and that were created by the specified source.
- [`sumQuantity()`](hkstatistics/sumquantity().md) — Returns the sum of all the samples that match the query.
- [`sumQuantity(for:)`](hkstatistics/sumquantity(for_)~d4de51.md) — Returns the sum of all the samples that match the query and that were created by the specified source.
- [`duration()`](hkstatistics/duration().md) — Returns the total duration covering all the samples that match the query.
- [`duration(for:)`](hkstatistics/duration(for_)~cc05fc.md) — Returns the total duration covering all the samples created by the specified source that also match the query.

### Getting the Most Recent Quantity

- [`mostRecentQuantity()`](hkstatistics/mostrecentquantity().md) — Returns the most recent value from all the samples that match the query.
- [`mostRecentQuantity(for:)`](hkstatistics/mostrecentquantity(for_)~f3c956.md) — Returns the most recent value from all the samples that match the query and were created by the specified source.
- [`mostRecentQuantityDateInterval()`](hkstatistics/mostrecentquantitydateinterval().md) — Returns the date interval of the most recent sample that matches the query.
- [`mostRecentQuantityDateInterval(for:)`](hkstatistics/mostrecentquantitydateinterval(for_)~88433d.md) — Returns the date interval of the most recent sample that matches the query and was created by the specified source.

### Initializers

- [`init(coder:)`](hkstatistics/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Statistics

- [Executing Statistical Queries](executing-statistical-queries.md) — Create and run statistical queries.
- [Executing Statistics Collection Queries](executing-statistics-collection-queries.md) — Calculate statistical data for graphs and charts.
- [`HKStatisticsQueryDescriptor`](hkstatisticsquerydescriptor.md) — A query descriptor that calculates the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKStatisticsQuery`](hkstatisticsquery.md) — A query that performs statistical calculations over a set of matching quantity samples, and returns the results.
- [`HKStatisticsCollectionQueryDescriptor`](hkstatisticscollectionquerydescriptor.md) — A query descriptor that gathers a collection of statistics calculated over a series of fixed-length time intervals.
- [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) — A query that performs multiple statistics queries over a series of fixed-length time intervals.
- [`HKStatisticsCollection`](hkstatisticscollection.md) — An object that manages a collection of statistics, representing the results calculated over separate time intervals.
- [`HKStatisticsOptions`](hkstatisticsoptions.md) — Options for specifying the statistic to calculate.
