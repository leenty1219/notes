---
title: "workoutActivities"
path: /documentation/healthkit/hkworkout/workoutactivities
url: https://developer.apple.com/documentation/healthkit/hkworkout/workoutactivities
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# workoutActivities

*Instance Property*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var workoutActivities: [HKWorkoutActivity] { get }
```

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## See Also

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
