---
title: "HKWorkoutRouteBuilder"
path: /documentation/healthkit/hkworkoutroutebuilder
url: https://developer.apple.com/documentation/healthkit/hkworkoutroutebuilder
kind: class
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKWorkoutRouteBuilder

*Class*

A builder object that incrementally constructs a workout route.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
class HKWorkoutRouteBuilder
```

## Overview

To create a workout route, use [`seriesBuilder(for:)`](hkworkoutbuilder/seriesbuilder(for_)~e1ef5a.md) to instantiate a [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md), and provide it with location data throughout the workout. After the workout ends, call the builder’s [`finishRoute(with:metadata:completion:)`](hkworkoutroutebuilder/finishroute(with_metadata_completion_)~74df6b.md) method to construct the route. Instantiating a [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) directly is discouraged. For detailed instructions, see [Creating a workout route](creating-a-workout-route.md).

## Topics

### Creating the builder

- [`seriesBuilder(for:)`](hkworkoutbuilder/seriesbuilder(for_)~e1ef5a.md) — Returns the series builder for the specified type, creating a new builder, if necessary.
- [`init(healthStore:device:)`](hkworkoutroutebuilder/init(healthstore_device_)~1bd2f9.md) — Creates and returns a new workout route builder.

### Building the route

- [`finishRoute(with:metadata:completion:)`](hkworkoutroutebuilder/finishroute(with_metadata_completion_)~74df6b.md) — Creates, saves, and associates the route with the provided workout.
- [`insertRouteData(_:completion:)`](hkworkoutroutebuilder/insertroutedata(__completion_)~421912.md) — Adds route data to the builder.
- [`addMetadata(_:completion:)`](hkworkoutroutebuilder/addmetadata(__completion_)~b72d5e.md) — Adds metadata to the builder.

## Relationships

### Inherits From

- [`HKSeriesBuilder`](hkseriesbuilder.md) — An abstract base class for building series samples.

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

### Route data

- [Creating a workout route](creating-a-workout-route.md) — Record the user’s route during a workout.
- [Reading route data](reading-route-data.md) — Access the user’s route for a workout.
- [`HKWorkoutRoute`](hkworkoutroute.md) — A sample that contains a workout’s route data.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKWorkoutRouteTypeIdentifier`](hkworkoutroutetypeidentifier.md) — A series sample containing location data that defines the route the user took during a workout.
- [`HKSeriesBuilder`](hkseriesbuilder.md) — An abstract base class for building series samples.
- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.
