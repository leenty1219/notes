---
title: "HKElectrocardiogramQuery"
path: /documentation/healthkit/hkelectrocardiogramquery
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogramquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKElectrocardiogramQuery

*Class*

A query that returns the underlying voltage measurements for an electrocardiogram sample.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKElectrocardiogramQuery
```

## Overview

Use the [`HKElectrocardiogramQuery`](hkelectrocardiogramquery.md) query to access the individual voltage measurements associated with an [`HKElectrocardiogram`](hkelectrocardiogram.md) sample.

```swift
// Create a query for the voltage measurements
let voltageQuery = HKElectrocardiogramQuery(ecgSample) { (query, result) in
    switch(result) {
    
    case .measurement(let measurement):
        if let voltageQuantity = measurement.quantity(for: .appleWatchSimilarToLeadI) {
            // Do something with the voltage quantity here.

        }
    
    case .done:
        // No more voltages. Finish processing the existing voltages.

    case .error(let error):
        // Handle the error here.

    }
}

// Execute the query.
healthStore.execute(voltageQuery)
```

The query calls the data handler once for each voltage measurement, passing a [`HKElectrocardiogramQuery.Result.measurement(_:)`](hkelectrocardiogramquery/result/measurement(__)~5544f0.md) instance that contains the voltage data. After it has sent all the voltage measurements, the query calls the data handler one last time, passing [`HKElectrocardiogramQuery.Result.done`](hkelectrocardiogramquery/result/done.md). If an error occurs, it stops collecting voltage data and passes [`HKElectrocardiogramQuery.Result.error(_:)`](hkelectrocardiogramquery/result/error(__)~17d764.md) instead.

Electrocardiogram queries are immutable: You set query’s properties when you create it, and they don’t change.

## Topics

### Creating the Query

- [`init(_:dataHandler:)`](hkelectrocardiogramquery/init(__datahandler_)~ac3760.md) — Creates a new electrocardiogram query object.

### Accessing the Results

- [`HKElectrocardiogramQuery.Result`](hkelectrocardiogramquery/result.md) — Partial results for an electrocardiogram query.
- [`init(electrocardiogram:dataHandler:)`](hkelectrocardiogramquery/init(electrocardiogram_datahandler_)~8a3b05.md) — Creates a new electrocardiogram query object.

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

### Series queries

- [`HKQuantitySeriesSampleQueryDescriptor`](hkquantityseriessamplequerydescriptor.md) — A query interface that reads the series data associated with quantity samples using Swift concurrency.
- [`HKQuantitySeriesSampleQuery`](hkquantityseriessamplequery.md) — A query that accesses the series data associated with a quantity sample.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKHeartbeatSeriesQueryDescriptor`](hkheartbeatseriesquerydescriptor.md) — A query interface that reads the heartbeat series data stored in a heartbeat sample using Swift concurrency.
- [`HKHeartbeatSeriesQuery`](hkheartbeatseriesquery.md) — A query that returns the heartbeat data contained in a heartbeat series sample.
- [`HKElectrocardiogramQueryDescriptor`](hkelectrocardiogramquerydescriptor.md) — A query interface that reads the underlying voltage measurements for an electrocardiogram sample using Swift concurrency.
- [`HKWorkoutEffortRelationship`](hkworkouteffortrelationship.md)
- [`HKWorkoutEffortRelationshipQuery`](hkworkouteffortrelationshipquery.md)
