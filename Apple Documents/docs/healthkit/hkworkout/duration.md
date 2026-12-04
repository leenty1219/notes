---
title: "duration"
path: /documentation/healthkit/hkworkout/duration
url: https://developer.apple.com/documentation/healthkit/hkworkout/duration
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# duration

*Instance Property*

The workout’s duration.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var duration: TimeInterval { get }
```

## Mentioned in

- [Adding samples to a workout](../adding-samples-to-a-workout.md)

## Discussion

A workout’s duration can be specified in one of three ways. The [`init(activityType:start:end:)`](init(activitytype_start_end_)~46d0bf.md) method uses the time interval between the provided start and end dates. The [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md) method sets the duration to the provided value. And the [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_metadata_)~bc4e07.md) method calculates the total active duration based on the start and end dates and the workout events.

## See Also

### Accessing workout data

- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
