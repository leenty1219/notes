---
title: "HKHeartbeatSeriesQuery"
path: /documentation/healthkit/hkheartbeatseriesquery
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKHeartbeatSeriesQuery

*Class*

A query that returns the heartbeat data contained in a heartbeat series sample.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKHeartbeatSeriesQuery
```

## Topics

### Creating a Heartbeat Series Query

- [`init(heartbeatSeries:dataHandler:)`](hkheartbeatseriesquery/init(heartbeatseries_datahandler_)~2a43c2.md) — Creates a new heartbeat series query.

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
- [`HKElectrocardiogramQueryDescriptor`](hkelectrocardiogramquerydescriptor.md) — A query interface that reads the underlying voltage measurements for an electrocardiogram sample using Swift concurrency.
- [`HKElectrocardiogramQuery`](hkelectrocardiogramquery.md) — A query that returns the underlying voltage measurements for an electrocardiogram sample.
- [`HKWorkoutEffortRelationship`](hkworkouteffortrelationship.md)
- [`HKWorkoutEffortRelationshipQuery`](hkworkouteffortrelationshipquery.md)
