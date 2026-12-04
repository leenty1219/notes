---
title: "HKSeriesBuilder"
path: /documentation/healthkit/hkseriesbuilder
url: https://developer.apple.com/documentation/healthkit/hkseriesbuilder
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKSeriesBuilder

*Class*

An abstract base class for building series samples.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKSeriesBuilder
```

## Overview

Never instantiate [`HKSeriesBuilder`](hkseriesbuilder.md) objects directly. Instead, user one of the concrete subclasses (for example, the [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) class).

## Topics

### Managing series generation

- [`discard()`](hkseriesbuilder/discard().md) — Invalidates the builder and discards the collected data.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKHeartbeatSeriesBuilder`](hkheartbeatseriesbuilder.md) — A builder object for incrementally building a heartbeat series.
- [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) — A builder object that incrementally constructs a workout route.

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
- [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) — A builder object that incrementally constructs a workout route.
- [`HKWorkoutRoute`](hkworkoutroute.md) — A sample that contains a workout’s route data.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKWorkoutRouteTypeIdentifier`](hkworkoutroutetypeidentifier.md) — A series sample containing location data that defines the route the user took during a workout.
- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.
