---
title: "HKWorkoutRoute"
path: /documentation/healthkit/hkworkoutroute
url: https://developer.apple.com/documentation/healthkit/hkworkoutroute
kind: class
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKWorkoutRoute

*Class*

A sample that contains a workout’s route data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
class HKWorkoutRoute
```

## Mentioned in

- [Reading route data](reading-route-data.md)
- [Creating a workout route](creating-a-workout-route.md)

## Overview

When creating a workout route, you do not instantiate the [`HKWorkoutRoute`](hkworkoutroute.md) objects directly. Instead, create a [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) object, and provide it with location data throughout the workout. After the workout ends, call the route builder’s  [`finishRoute(with:metadata:completion:)`](hkworkoutroutebuilder/finishroute(with_metadata_completion_)~74df6b.md) method to create the route. For detailed instructions, see [Creating a workout route](creating-a-workout-route.md).

The route’s location data is stored as an array of [`CLLocation`](../corelocation/cllocation.md) objects. Because the route may contain a large number of location objects, use a [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) object to asynchronously read the location data from the HealthKit store in batches. For more information, see [Reading route data](reading-route-data.md).

### Using workout routes

As with many HealthKit classes, don’t subclass the [`HKWorkoutRoute`](hkworkoutroute.md) class. You can extend [`HKWorkoutRoute`](hkworkoutroute.md) objects by adding custom metadata keys and values to the metadata dictionary when the object is created.

## Relationships

### Inherits From

- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Route data

- [Creating a workout route](creating-a-workout-route.md) — Record the user’s route during a workout.
- [Reading route data](reading-route-data.md) — Access the user’s route for a workout.
- [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) — A builder object that incrementally constructs a workout route.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKWorkoutRouteTypeIdentifier`](hkworkoutroutetypeidentifier.md) — A series sample containing location data that defines the route the user took during a workout.
- [`HKSeriesBuilder`](hkseriesbuilder.md) — An abstract base class for building series samples.
- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.
