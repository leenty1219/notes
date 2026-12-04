---
title: "totalDistance"
path: /documentation/healthkit/hkworkout/totaldistance
url: https://developer.apple.com/documentation/healthkit/hkworkout/totaldistance
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# totalDistance

*Instance Property*

The total distance traveled during the workout.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var totalDistance: HKQuantity? { get }
```

## Mentioned in

- [Adding samples to a workout](../adding-samples-to-a-workout.md)

## Discussion

This property contains a quantity using length units, or `nil`.

> **Note**
>
>  Provide a total distance value whenever the distance traveled is relevant to the workout type. In addition, add distance samples to a workout using the [`add(_:to:completion:)`](../hkhealthstore/add(__to_completion_)~14943b.md) method. These samples should sum up to the total distance, while providing detailed information about how the intensity changes over the duration of the workout.

## See Also

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
