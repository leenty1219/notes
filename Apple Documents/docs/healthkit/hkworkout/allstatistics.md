---
title: "allStatistics"
path: /documentation/healthkit/hkworkout/allstatistics
url: https://developer.apple.com/documentation/healthkit/hkworkout/allstatistics
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# allStatistics

*Instance Property*

A dictionary that contains all the statistics for the workout.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var allStatistics: [HKQuantityType : HKStatistics] { get }
```

## Discussion

HealthKit calculates an [`HKStatistics`](../hkstatistics.md) object for each [`HKQuantityType`](../hkquantitytype.md), based on the [`HKQuantitySample`](../hkquantitysample.md) objects associated with the containing workout.

## See Also

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
