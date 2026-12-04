---
title: "HKWorkoutBuilder"
path: /documentation/healthkit/hkworkoutbuilder
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder
kind: class
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# HKWorkoutBuilder

*Class*

A builder object that incrementally constructs a workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
class HKWorkoutBuilder
```

## Mentioned in

- [Accessing workout zone data](accessing-workout-zone-data.md)

## Overview

Incrementally collect samples and events associated with a workout. When the workout ends, call [`finishWorkout(completion:)`](hkworkoutbuilder/finishworkout(completion_)~74646c.md) to create an [`HKWorkout`](hkworkout.md) sample and save it to the HealthKit store.

For watchOS, use an [`HKWorkoutSession`](hkworkoutsession.md) and an [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) instead.

## Topics

### Creating the builder

- [`init(healthStore:configuration:device:)`](hkworkoutbuilder/init(healthstore_configuration_device_)~645b55.md) — Returns a new workout builder object that is not connected to a workout session or other data source.
- [`device`](hkworkoutbuilder/device.md) — The device associated with the workout.
- [`workoutConfiguration`](hkworkoutbuilder/workoutconfiguration.md) — The configuration information for the workout.

### Starting the workout

- [`beginCollection(withStart:completion:)`](hkworkoutbuilder/begincollection(withstart_completion_)~20cc9c.md) — Sets the workout’s start date and begins building the workout.
- [`startDate`](hkworkoutbuilder/startdate.md) — The workout’s start date and time.
- [`elapsedTime(at:)`](hkworkoutbuilder/elapsedtime(at_)~8e387c.md) — Calculates the duration of the workout at the specified time.

### Associating samples with the workout

- [`add(_:completion:)`](hkworkoutbuilder/add(__completion_)~03431d.md) — Adds a sample to be associated with the workout.
- [`seriesBuilder(for:)`](hkworkoutbuilder/seriesbuilder(for_)~e1ef5a.md) — Returns the series builder for the specified type, creating a new builder, if necessary.
- [`statistics(for:)`](hkworkoutbuilder/statistics(for_)~e7f2b2.md) — Returns the statistics calculated for matching samples added to the workout.

### Adding metadata to the workout

- [`addMetadata(_:completion:)`](hkworkoutbuilder/addmetadata(__completion_)~b72d5e.md) — Adds metadata to be saved with the workout.
- [`metadata`](hkworkoutbuilder/metadata.md) — The metadata the builder saves with the workout.

### Adding events to the workout

- [`addWorkoutEvents(_:completion:)`](hkworkoutbuilder/addworkoutevents(__completion_)~05d811.md) — Adds a workout event to the builder.
- [`workoutEvents`](hkworkoutbuilder/workoutevents.md) — The list of events added to the workout.

### Managing workout activities

- [`addWorkoutActivity(_:completion:)`](hkworkoutbuilder/addworkoutactivity(__completion_)~f206b4.md) — Adds a workout activity to the workout builder.
- [`updateActivity(uuid:adding:completion:)`](hkworkoutbuilder/updateactivity(uuid_adding_completion_)~830860.md) — Adds metadata to a workout activity that you’ve already added to the workout builder.
- [`updateActivity(uuid:end:completion:)`](hkworkoutbuilder/updateactivity(uuid_end_completion_)~c445a0.md) — Sets the end date for a workout activity that you’ve already added to the workout builder.
- [`workoutActivities`](hkworkoutbuilder/workoutactivities.md)

### Ending the workout

- [`endCollection(withEnd:completion:)`](hkworkoutbuilder/endcollection(withend_completion_)~2132de.md) — Stops the collection of data, sets the workout’s end date, and deactivates the workout builder.
- [`endDate`](hkworkoutbuilder/enddate.md) — The workout’s end date and time.
- [`finishWorkout(completion:)`](hkworkoutbuilder/finishworkout(completion_)~74646c.md) — Creates the workout, using the samples and events added to the builder, and saves it to the HealthKit store.
- [`discardWorkout()`](hkworkoutbuilder/discardworkout().md) — Stops the collection of data and discards the current results without saving the workout.

### Accessing workout statistics

- [`allStatistics`](hkworkoutbuilder/allstatistics.md) — A dictionary that contains all the statistics for the workout builder.

### Configuring zone data

- [`setCustomZoneConfiguration(_:for:)`](hkworkoutbuilder/setcustomzoneconfiguration(__for_)~da58c6.md) — Overrides the preferred zone configuration with a custom zone for the current workout.
- [`zoneConfiguration(for:)`](hkworkoutbuilder/zoneconfiguration(for_)~01a5af.md) — Returns the zone configuration for the specified quantity type.
- [`zoneGroup(for:)`](hkworkoutbuilder/zonegroup(for_)~fc486f.md) — Returns the current zone group for the specified quantity type.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.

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

### Samples

- [Adding samples to a workout](adding-samples-to-a-workout.md) — Create associated samples that add details to a workout.
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md) — Read series data from condensed workouts.
- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md) — Partition multisport and interval workouts into activities that represent the different parts of the workout.
- [`HKWorkout`](hkworkout.md) — A workout sample that stores information about a single physical activity.
- [`HKWorkoutActivity`](hkworkoutactivity.md) — An object that describes an activity within a longer workout.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKWorkoutTypeIdentifier`](hkworkouttypeidentifier.md) — The workout type identifier.
- [`HKWorkoutActivityType`](hkworkoutactivitytype.md) — The type of activity performed during a workout.
- [`HKWorkoutSessionType`](hkworkoutsessiontype.md) — The type of session.
- [`HKWorkoutEvent`](hkworkoutevent.md) — An object representing an important event during a workout.
