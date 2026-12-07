---
title: "HKStatisticsCollection"
path: /documentation/healthkit/hkstatisticscollection
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollection
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKStatisticsCollection

*Class*

An object that manages a collection of statistics, representing the results calculated over separate time intervals.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKStatisticsCollection
```

## Overview

For more information on statistics objects, see [`HKStatistics`](hkstatistics.md). For more information on calculating statistics over consecutive time intervals, see [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md).

## Topics

### Accessing Statistics Collections

- [`statistics()`](hkstatisticscollection/statistics().md) — Returns an array of statistics objects representing the populated time intervals covered by the statistics collection query.
- [`statistics(for:)`](hkstatisticscollection/statistics(for_)~e7f2b2.md) — Returns the statistics object for the time interval that contains the provided date.
- [`enumerateStatistics(from:to:with:)`](hkstatisticscollection/enumeratestatistics(from_to_with_)~3cd212.md) — Enumerates the statistics objects for all the time intervals from the start date until the end date.

### Getting Information About Statistics Collections

- [`sources()`](hkstatisticscollection/sources().md) — Returns a set containing all the sources that had samples matched by the statistics collection query.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`HKStatisticsCollectionQuery`](hkstatisticscollectionquery.md) — A query that performs multiple statistics queries over a series of fixed-length time intervals.
- [`HKStatistics`](hkstatistics.md) — An object that represents the result of calculating the minimum, maximum, average, or sum over a set of samples from the HealthKit store.
- [`HKStatisticsOptions`](hkstatisticsoptions.md) — Options for specifying the statistic to calculate.
