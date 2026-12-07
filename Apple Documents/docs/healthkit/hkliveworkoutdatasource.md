---
title: "HKLiveWorkoutDataSource"
path: /documentation/healthkit/hkliveworkoutdatasource
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutdatasource
kind: class
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+"
---

# HKLiveWorkoutDataSource

*Class*

A data source that automatically provides live data from an active workout session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS, watchOS 5.0+

```swift
class HKLiveWorkoutDataSource
```

## Mentioned in

- [Running workout sessions](running-workout-sessions.md)

## Topics

### Creating a live data source

- [`init(healthStore:workoutConfiguration:)`](hkliveworkoutdatasource/init(healthstore_workoutconfiguration_)~9f8546.md) — Creates a new data source based on the provided workout configuration.
- [`typesToCollect`](hkliveworkoutdatasource/typestocollect.md) — The quantity type samples that the data source automatically sends to the workout builder.

### Calculating statistics

- [`enableCollection(for:predicate:)`](hkliveworkoutdatasource/enablecollection(for_predicate_)~e82302.md) — Begins automatically calculating statistics for samples that match the quantity type and predicate.
- [`disableCollection(for:)`](hkliveworkoutdatasource/disablecollection(for_)~049981.md) — Stops automatically calculating statistics for the quantity type.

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

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutSession`](hkworkoutsession.md) — A session that tracks a person’s workout.
- [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) — An object that contains configuration information about a workout session.
- [`HKWorkoutSessionState`](hkworkoutsessionstate.md) — A workout session’s state.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
