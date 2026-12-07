---
title: "HKQuantitySeriesSampleQuery"
path: /documentation/healthkit/hkquantityseriessamplequery
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplequery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKQuantitySeriesSampleQuery

*Class*

A query that accesses the series data associated with a quantity sample.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKQuantitySeriesSampleQuery
```

## Mentioned in

- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)

## Overview

Use a series query to access the individual [`HKQuantity`](hkquantity.md) objects added to a sample using an [`HKQuantitySeriesSampleBuilder`](hkquantityseriessamplebuilder.md).

> **Important**
>
>  For many common calculations, consider using a statistical query instead. Statistical queries correctly handle quantity data, whether the samples represent a single quantity or a series.

## Topics

### Creating a Series Query

- [`init(quantityType:predicate:quantityHandler:)`](hkquantityseriessamplequery/init(quantitytype_predicate_quantityhandler_)~879001.md) — Creates a new query for a series of the specified quantity type.
- [`includeSample`](hkquantityseriessamplequery/includesample.md) — A Boolean value that determines whether the query should return the series sample.
- [`orderByQuantitySampleStartDate`](hkquantityseriessamplequery/orderbyquantitysamplestartdate.md) — A Boolean value that determines whether the query groups the results based on the quantity sample’s start date.

### Deprecated Mehtods

- [`init(sample:quantityHandler:)`](hkquantityseriessamplequery/init(sample_quantityhandler_)~e49cd2.md) — Creates a new series query. *(deprecated)*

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

### Related Documentation

- [`HKQuantitySeriesSampleBuilder`](hkquantityseriessamplebuilder.md) — A builder object for incrementally building a sample that contains multiple quantities.
- [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) — A sample that represents a cumulative quantity.
- [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) — A sample that represents a discrete quantity.

### Series queries

- [`HKQuantitySeriesSampleQueryDescriptor`](hkquantityseriessamplequerydescriptor.md) — A query interface that reads the series data associated with quantity samples using Swift concurrency.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKHeartbeatSeriesQueryDescriptor`](hkheartbeatseriesquerydescriptor.md) — A query interface that reads the heartbeat series data stored in a heartbeat sample using Swift concurrency.
- [`HKHeartbeatSeriesQuery`](hkheartbeatseriesquery.md) — A query that returns the heartbeat data contained in a heartbeat series sample.
- [`HKElectrocardiogramQueryDescriptor`](hkelectrocardiogramquerydescriptor.md) — A query interface that reads the underlying voltage measurements for an electrocardiogram sample using Swift concurrency.
- [`HKElectrocardiogramQuery`](hkelectrocardiogramquery.md) — A query that returns the underlying voltage measurements for an electrocardiogram sample.
- [`HKWorkoutEffortRelationship`](hkworkouteffortrelationship.md)
- [`HKWorkoutEffortRelationshipQuery`](hkworkouteffortrelationshipquery.md)
