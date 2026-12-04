---
title: "HKWorkoutActivity"
path: /documentation/healthkit/hkworkoutactivity
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKWorkoutActivity

*Class*

An object that describes an activity within a longer workout.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKWorkoutActivity
```

## Mentioned in

- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md)

## Overview

Workout activity objects partition a workout into a set of separate activities. For example, you can use workout activities to record the swim, bike, and running portions of a multisport event, like a triathlon, or to represent the active and rest periods during interval training. All [`HKWorkout`](hkworkout.md) instances have at least one associated [`HKWorkoutActivity`](hkworkoutactivity.md). If you don’t explicitly set workout activities, HealthKit assigns a workout activity that matches the [`HKWorkout`](hkworkout.md) object’s activity type. For more information, see [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md).

## Topics

### Creating workout activities

- [`init(workoutConfiguration:start:end:metadata:)`](hkworkoutactivity/init(workoutconfiguration_start_end_metadata_)~fccd76.md) — Creates a workout activity using the provided configuration, start date, end date, and metadata.

### Accessing workout data

- [`uuid`](hkworkoutactivity/uuid.md) — The activity’s universally unique identifier (UUID).
- [`startDate`](hkworkoutactivity/startdate.md) — The activitiy’s start date and time.
- [`endDate`](hkworkoutactivity/enddate.md) — The activity’s end date and time.
- [`duration`](hkworkoutactivity/duration.md) — The activity’s duration, measured in seconds.
- [`allStatistics`](hkworkoutactivity/allstatistics.md) — A dictionary that contains all the statistics for the activity.
- [`statistics(for:)`](hkworkoutactivity/statistics(for_)~e7f2b2.md) — Returns the activity’s statistics for the provided quantity type.
- [`metadata`](hkworkoutactivity/metadata.md) — Metadata that describes the activity.
- [`workoutConfiguration`](hkworkoutactivity/workoutconfiguration.md) — The configuration information for this part of the workout.
- [`workoutEvents`](hkworkoutactivity/workoutevents.md) — An array of events associated with the containing workout and occurring during the activity’s duration.

### Accessing zone data

- [`zoneGroupsByType`](hkworkoutactivity/zonegroupsbytype.md) — A property that contains a dictionary that maps quantity types to their zone groups for this activity.
- [`zoneGroup(for:)`](hkworkoutactivity/zonegroup(for_)~fc486f.md) — Returns a zone group for the specified quantity type.

### Specifying predicate key paths

- [`HKPredicateKeyPathWorkoutActivity`](hkpredicatekeypathworkoutactivity.md) — The key path for accessing a specific workout activity.
- [`HKPredicateKeyPathWorkoutActivityType`](hkpredicatekeypathworkoutactivitytype.md) — The key path for accessing activities that match a workout activity type.
- [`HKPredicateKeyPathWorkoutActivityStartDate`](hkpredicatekeypathworkoutactivitystartdate.md) — The key path for accessing activities with a matching start date.
- [`HKPredicateKeyPathWorkoutActivityEndDate`](hkpredicatekeypathworkoutactivityenddate.md) — The key path for accessing activities with a matching end date.
- [`HKPredicateKeyPathWorkoutActivityDuration`](hkpredicatekeypathworkoutactivityduration.md) — The key path for accessing activities with a matching duration.
- [`HKPredicateKeyPathWorkoutActivityAverageQuantity`](hkpredicatekeypathworkoutactivityaveragequantity.md) — The key path for accessing activities with a matching average quantity.
- [`HKPredicateKeyPathWorkoutActivityMaximumQuantity`](hkpredicatekeypathworkoutactivitymaximumquantity.md) — The key path for accessing activities with a matching maximum quantity.
- [`HKPredicateKeyPathWorkoutActivityMinimumQuantity`](hkpredicatekeypathworkoutactivityminimumquantity.md) — The key path for accessing activities with a matching minimum quantity.
- [`HKPredicateKeyPathWorkoutActivitySumQuantity`](hkpredicatekeypathworkoutactivitysumquantity.md) — The key path for accessing activities with a matching sum.

### Initializers

- [`init(coder:)`](hkworkoutactivity/init(coder_)~4dd5ba.md)
- [`init(workoutConfiguration:startDate:endDate:metadata:)`](hkworkoutactivity/init(workoutconfiguration_startdate_enddate_metadata_)~7c0d01.md)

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
- [`HKWorkoutBuilder`](hkworkoutbuilder.md) — A builder object that incrementally constructs a workout.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKWorkoutTypeIdentifier`](hkworkouttypeidentifier.md) — The workout type identifier.
- [`HKWorkoutActivityType`](hkworkoutactivitytype.md) — The type of activity performed during a workout.
- [`HKWorkoutSessionType`](hkworkoutsessiontype.md) — The type of session.
- [`HKWorkoutEvent`](hkworkoutevent.md) — An object representing an important event during a workout.
