---
title: "HKWorkout"
path: /documentation/healthkit/hkworkout
url: https://developer.apple.com/documentation/healthkit/hkworkout
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkout

*Class*

A workout sample that stores information about a single physical activity.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKWorkout
```

## Mentioned in

- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md)
- [About the HealthKit framework](about-the-healthkit-framework.md)
- [Creating a workout route](creating-a-workout-route.md)

## Overview

The [`HKWorkout`](hkworkout.md) class is a concrete subclass of the [`HKSample`](hksample.md) class; however, they behave somewhat differently than other sample types.

- You don’t need a specific type identifier to create the [`HKWorkoutType`](hkworkouttype.md) instance. All workouts use the same type identifier.
- You must provide an [`HKWorkoutActivityType`](hkworkoutactivitytype.md) value for each workout. This value defines the type of activity performed during the workout.
- After saving the workout to the HealthKit store, you must associate additional samples with the workout (for example, active energy burned or distance samples). These samples provide fine-grained details. Use the [`add(_:to:completion:)`](hkhealthstore/add(__to_completion_)~14943b.md) method to associate them with the workout.

![An illustration showing how a workout is created and added to the store.](https://developer.apple.com/images/com.apple.healthkit/media-3570087@2x.png)

The workout records a summary of information about a single physical activity (for example, the duration, total distance, and total energy burned). It also acts as a container for other [`HKSample`](hksample.md) objects. You can associate any number of samples with a workout, adding details over the course of the workout. For example, you may want to break a single run into a number of shorter intervals, and then add samples to track the user’s heart rate, energy burned, distance traveled, and steps taken for each interval. For more information, see [Adding samples to a workout](adding-samples-to-a-workout.md).

> **Note**
>
>  If a workout has summary information, it also needs a set of associated samples that add up to the summary’s total. See [Adding samples to a workout](adding-samples-to-a-workout.md).

HealthKit supports a wide range of activity types. For a complete list, see [`HKWorkoutActivityType`](hkworkoutactivitytype.md).

Workouts are mostly immutable. You set their properties when you instantiate the workout, and they can’t change. However, you can continue to add samples to the workouts.

### Fill the Activity rings

Workouts can contribute to the Move and Exercise rings in the Activity app. To affect the rings, you must associate one or more active energy burned samples with the workout. Additionally:

- In watchOS. Use a workout session to track the user’s activity. When the session has ended, create a workout object and the associated active energy burned samples. For more information, see [`HKWorkoutSession`](hkworkoutsession.md).

The system updates the Move ring based on the active energy burned samples. It updates the Exercise ring based on the amount of time the user spent actually exerting themselves during the workout session, as calculated by the watch’s sensors.

- In iOS. No additional work is necessary. Workout objects automatically contribute to both the Move and Exercise rings. The Exercise ring increases by the workout’s total duration, and the Move ring increases by the number of calories in the associated active energy burned samples. HealthKit also increases the Stand ring by one hour for each wall-clock hour that the workout overlaps.

Create and save workouts on the device that makes the most sense for your application—typically the device processing the user’s workout.

### Extend workouts

As with many HealthKit classes, don’t subclass the [`HKWorkout`](hkworkout.md) class. You may extend workouts by adding metadata with custom keys as appropriate for your app.

For more information, see the methods [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md) and [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_metadata_)~bc4e07.md).

## Topics

### Creating workouts

- [`init(activityType:start:end:)`](hkworkout/init(activitytype_start_end_)~46d0bf.md) — Instantiates a new workout. *(deprecated)*
- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md) — Instantiates a new workout that includes the energy burned, distance, and metadata for the workout. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_metadata_)~bc4e07.md) — Instantiates a new workout whose duration is calculated based on the start and end dates and the provided workout events. *(deprecated)*
- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:device:metadata:)`](hkworkout/init(activitytype_start_end_duration_totalenergyburned_totaldistance_device_metadata_)~049e7b.md) — Instantiates a new workout activity that includes the device that produced the sample data. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:device:metadata:)`](hkworkout/init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_device_metadata_)~f86b6f.md) — Instantiates a workout that includes both workout events and the device that produced the sample data. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalFlightsClimbed:device:metadata:)`](hkworkout/init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalflightsclimbed_device_metadata_)~d48f16.md) — Instantiates a workout using a variety of data, including the number of flights of stairs climbed. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalSwimmingStrokeCount:device:metadata:)`](hkworkout/init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalswimmingstrokecount_device_metadata_)~280ce5.md) — Instantiates a workout using a variety of data, including the number of strokes while swimming. *(deprecated)*

### Accessing workout data

- [`duration`](hkworkout/duration.md) — The workout’s duration.
- [`workoutActivityType`](hkworkout/workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](hkworkout/workoutactivities.md)
- [`workoutEvents`](hkworkout/workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](hkworkout/statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](hkworkout/allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](hkworkout/totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](hkworkout/totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](hkworkout/totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](hkworkout/totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*

### Accessing zone data

- [`zoneGroupsByType`](hkworkout/zonegroupsbytype.md) — A property that contains a dictionary that maps quantity types to their zone groups for this workout.
- [`zoneGroup(for:)`](hkworkout/zonegroup(for_)~fc486f.md) — Returns the current zone group for the specified quantity type.

### Specifying sort identifiers

- [`HKWorkoutSortIdentifierDuration`](hkworkoutsortidentifierduration.md) — A constant for sorting workouts based on their duration.
- [`HKWorkoutSortIdentifierTotalDistance`](hkworkoutsortidentifiertotaldistance.md) — A constant for sorting workouts based on their total distance.
- [`HKWorkoutSortIdentifierTotalEnergyBurned`](hkworkoutsortidentifiertotalenergyburned.md) — A constant for sorting workouts based on the total energy burned.

### Specifying predicate key paths

- [`HKPredicateKeyPathWorkoutType`](hkpredicatekeypathworkouttype.md) — The key path for accessing the workout’s type.
- [`HKPredicateKeyPathWorkoutDuration`](hkpredicatekeypathworkoutduration.md) — The key path for accessing the workout’s duration.
- [`HKPredicateKeyPathWorkoutTotalDistance`](hkpredicatekeypathworkouttotaldistance.md) — The key path for accessing the workout’s total distance. *(deprecated)*
- [`HKPredicateKeyPathWorkoutTotalEnergyBurned`](hkpredicatekeypathworkouttotalenergyburned.md) — The key path for accessing the workout’s total energy burned. *(deprecated)*
- [`HKPredicateKeyPathWorkoutAverageQuantity`](hkpredicatekeypathworkoutaveragequantity.md) — The key path for accessing workouts with a matching average quantity.
- [`HKPredicateKeyPathWorkoutMaximumQuantity`](hkpredicatekeypathworkoutmaximumquantity.md) — The key path for accessing workouts with a matching maximum quantity.
- [`HKPredicateKeyPathWorkoutMinimumQuantity`](hkpredicatekeypathworkoutminimumquantity.md) — The key path for accessing workouts with a matching minimum quantity.
- [`HKPredicateKeyPathWorkoutSumQuantity`](hkpredicatekeypathworkoutsumquantity.md) — The key path for accessing workouts with a matching sum.

### Specifying metadata keys

- [Workout Metadata Keys](workout-metadata-keys.md) — Constants that can be used to add metadata to workouts.

### Setting additional properties

- [`workoutPlan`](hkworkout/workoutplan.md)

### Initializers

- [`init(activityType:startDate:endDate:)`](hkworkout/init(activitytype_startdate_enddate_)~7e6842.md) *(deprecated)*
- [`init(activityType:startDate:endDate:duration:totalEnergyBurned:totalDistance:device:metadata:)`](hkworkout/init(activitytype_startdate_enddate_duration_totalenergyburned_totaldistance_device_metadata_)~61e6c9.md) *(deprecated)*
- [`init(activityType:startDate:endDate:duration:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_startdate_enddate_duration_totalenergyburned_totaldistance_metadata_)~6f9406.md) *(deprecated)*
- [`init(activityType:startDate:endDate:workoutEvents:totalEnergyBurned:totalDistance:device:metadata:)`](hkworkout/init(activitytype_startdate_enddate_workoutevents_totalenergyburned_totaldistance_device_metadata_)~9d6afc.md) *(deprecated)*
- [`init(activityType:startDate:endDate:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](hkworkout/init(activitytype_startdate_enddate_workoutevents_totalenergyburned_totaldistance_metadata_)~732c6b.md) *(deprecated)*
- [`init(activityType:startDate:endDate:workoutEvents:totalEnergyBurned:totalDistance:totalFlightsClimbed:device:metadata:)`](hkworkout/init(activitytype_startdate_enddate_workoutevents_totalenergyburned_totaldistance_totalflightsclimbed_device_metadata_)~cc9a5e.md) *(deprecated)*
- [`init(activityType:startDate:endDate:workoutEvents:totalEnergyBurned:totalDistance:totalSwimmingStrokeCount:device:metadata:)`](hkworkout/init(activitytype_startdate_enddate_workoutevents_totalenergyburned_totaldistance_totalswimmingstrokecount_device_metada~e9cdeb.md) *(deprecated)*

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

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

### Samples

- [Adding samples to a workout](adding-samples-to-a-workout.md) — Create associated samples that add details to a workout.
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md) — Read series data from condensed workouts.
- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md) — Partition multisport and interval workouts into activities that represent the different parts of the workout.
- [`HKWorkoutActivity`](hkworkoutactivity.md) — An object that describes an activity within a longer workout.
- [`HKWorkoutBuilder`](hkworkoutbuilder.md) — A builder object that incrementally constructs a workout.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKWorkoutTypeIdentifier`](hkworkouttypeidentifier.md) — The workout type identifier.
- [`HKWorkoutActivityType`](hkworkoutactivitytype.md) — The type of activity performed during a workout.
- [`HKWorkoutSessionType`](hkworkoutsessiontype.md) — The type of session.
- [`HKWorkoutEvent`](hkworkoutevent.md) — An object representing an important event during a workout.
