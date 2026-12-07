---
title: "totalEnergyBurned"
path: /documentation/healthkit/hkworkout/totalenergyburned
url: https://developer.apple.com/documentation/healthkit/hkworkout/totalenergyburned
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)"
---

# totalEnergyBurned

*Instance Property*

The total active energy burned during the workout.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)

```swift
var totalEnergyBurned: HKQuantity? { get }
```

## Mentioned in

- [Adding samples to a workout](../adding-samples-to-a-workout.md)

## Discussion

This property contains a quantity using energy units, or `nil`.

> **Note**
>
>  Provide a total energy burned value whenever the active calories burned is relevant to the workout type. In addition, add active energy burned samples to a workout using the [`add(_:to:completion:)`](../hkhealthstore/add(__to_completion_)~14943b.md) method. These samples should sum up to the total energy, while providing detailed information about how the intensity changes over the duration of the workout.

## See Also

### Related Documentation

- [`splitTotalEnergy(_:start:end:resultsHandler:)`](../hkhealthstore/splittotalenergy(__start_end_resultshandler_)~7f26d0.md) — Calculates the active and resting energy burned based on the total energy burned over the given duration. *(deprecated)*

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
