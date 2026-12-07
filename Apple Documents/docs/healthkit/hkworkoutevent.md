---
title: "HKWorkoutEvent"
path: /documentation/healthkit/hkworkoutevent
url: https://developer.apple.com/documentation/healthkit/hkworkoutevent
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutEvent

*Class*

An object representing an important event during a workout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKWorkoutEvent
```

## Overview

You can use workout events to toggle a workout between an active and an inactive state, or to mark points of interest during a workout.

Workouts start in an active state. A pause event switches it to an inactive state; a resume event switches it back to an active state. Adding a pause event when the workout is already inactive, or a resume event when the workout is already active, does not affect the workout’s state. These events are ignored.

The lap, segment, and marker events are used to identify periods of interest during a workout. Use lap events to partition a workout into segments of equal distance. Segment events mark important periods during the workout, while markers identify important points in time.

## Topics

### Creating workout events

- [`init(type:dateInterval:metadata:)`](hkworkoutevent/init(type_dateinterval_metadata_)~d2b187.md) — Instantiates and returns a new workout event with the specified type, date interval, and metadata.

### Getting property data

- [`dateInterval`](hkworkoutevent/dateinterval.md) — The time and duration of the event.
- [`type`](hkworkoutevent/type.md) — The type of workout event.
- [`metadata`](hkworkoutevent/metadata.md) — The metadata associated with the workout event.

### Determining the event type

- [`HKWorkoutEventType`](hkworkouteventtype.md) — Constants that represent events occurring during a workout.

### Deprecated

- [`init(type:date:)`](hkworkoutevent/init(type_date_)~e2f23c.md) — Instantiates and returns a new workout event with the specified type and date. *(deprecated)*
- [`init(type:date:metadata:)`](hkworkoutevent/init(type_date_metadata_)~0d2496.md) — Instantiates and returns a new workout event with the specified type, date, and metadata. *(deprecated)*
- [`date`](hkworkoutevent/date.md) — The time when the transition occurred. *(deprecated)*

### Initializers

- [`init(coder:)`](hkworkoutevent/init(coder_)~4dd5ba.md)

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
- [`HKWorkoutSessionType`](hkworkoutsessiontype.md) — The type of session.
