---
title: "HKWorkoutSessionType"
path: /documentation/healthkit/hkworkoutsessiontype
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiontype
kind: enum
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+"
---

# HKWorkoutSessionType

*Enumeration*

The type of session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+

```swift
enum HKWorkoutSessionType
```

## Topics

### Types

- [`HKWorkoutSessionType.mirrored`](hkworkoutsessiontype/mirrored.md) — A mirrored session, running on the companion iOS device.
- [`HKWorkoutSessionType.primary`](hkworkoutsessiontype/primary.md) — A primary session running on watchOS.

### Initializers

- [`init(rawValue:)`](hkworkoutsessiontype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Samples

- [Adding samples to a workout](adding-samples-to-a-workout.md) — Create associated samples that add details to a workout.
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md) — Read series data from condensed workouts.
- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md) — Partition multisport and interval workouts into activities that represent the different parts of the workout.
- [`HKWorkout`](hkworkout.md) — A workout sample that stores information about a single physical activity.
- [`HKWorkoutActivity`](hkworkoutactivity.md) — An object that describes an activity within a longer workout.
- [`HKWorkoutBuilder`](hkworkoutbuilder.md) — A builder object that incrementally constructs a workout.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKWorkoutTypeIdentifier`](hkworkouttypeidentifier.md) — The workout type identifier.
- [`HKWorkoutActivityType`](hkworkoutactivitytype.md) — The type of activity performed during a workout.
- [`HKWorkoutEvent`](hkworkoutevent.md) — An object representing an important event during a workout.
