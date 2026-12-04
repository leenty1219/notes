---
title: "init(activityType:start:end:)"
path: /documentation/healthkit/hkworkout/init(activitytype:start:end:)
url: https://developer.apple.com/documentation/healthkit/hkworkout/init(activitytype:start:end:)
kind: init
module: HealthKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.0+ (deprecated 16.0), macOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 10.0)"
---

# init(activityType:start:end:)

*Initializer*

Instantiates a new workout.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.0+ (deprecated 16.0), macOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 10.0)

```swift
convenience init(activityType workoutActivityType: HKWorkoutActivityType, start startDate: Date, end endDate: Date)
```

## Parameters

- `workoutActivityType`: The type of activity being performed during the workout. For a list of possible activity types, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).
- `startDate`: The date and time when the activity started.
- `endDate`: The date and time when the activity ended. This date must be equal to or later than the start date.

## Return Value

A workout activity.

## Discussion

The workout’s duration is calculated from its start and end times. The workout’s total distance, total energy burned, workout events, device, and metadata are all set to `nil`.

**Swift**

```swift
let basketball = HKWorkout(activityType:HKWorkoutActivityType.Basketball,
                           startDate: start, endDate: end)
 
 
healthStore.saveObject(basketball) { (success, error) -> Void in
    guard success else {
        // Perform proper error handling here...
        fatalError("*** An error occurred while saving this " +
            "workout: \(error?.localizedDescription)")
    }
}
```

**Objective-C**

```objc
HKWorkout *basketball =
[HKWorkout workoutWithActivityType:HKWorkoutActivityTypeBasketball
                         startDate:start
                           endDate:end];
 
[self.healthStore
 saveObject:basketball
 withCompletion:^(BOOL success, NSError *error) {
 
     if (!success) {
         // Perform proper error handling here...
         NSLog(@"*** An error occurred while saving this "
               @"workout: %@ ***", error.localizedDescription);
     }
 
 }];
```

## See Also

### Related Documentation

- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`duration`](duration.md) — The workout’s duration.
- [`metadata`](../hkobject/metadata.md) — The metadata for this HealthKit object.
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.

### Creating workouts

- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md) — Instantiates a new workout that includes the energy burned, distance, and metadata for the workout. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_metadata_)~bc4e07.md) — Instantiates a new workout whose duration is calculated based on the start and end dates and the provided workout events. *(deprecated)*
- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:device:metadata:)`](init(activitytype_start_end_duration_totalenergyburned_totaldistance_device_metadata_)~049e7b.md) — Instantiates a new workout activity that includes the device that produced the sample data. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_device_metadata_)~f86b6f.md) — Instantiates a workout that includes both workout events and the device that produced the sample data. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalFlightsClimbed:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalflightsclimbed_device_metadata_)~d48f16.md) — Instantiates a workout using a variety of data, including the number of flights of stairs climbed. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalSwimmingStrokeCount:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalswimmingstrokecount_device_metadata_)~280ce5.md) — Instantiates a workout using a variety of data, including the number of strokes while swimming. *(deprecated)*
