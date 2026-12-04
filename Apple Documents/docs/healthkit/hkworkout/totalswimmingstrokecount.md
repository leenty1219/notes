---
title: "totalSwimmingStrokeCount"
path: /documentation/healthkit/hkworkout/totalswimmingstrokecount
url: https://developer.apple.com/documentation/healthkit/hkworkout/totalswimmingstrokecount
kind: property
module: HealthKit
platforms: "iOS 10.0+ (deprecated 18.0), iPadOS 10.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 3.0+ (deprecated 11.0)"
---

# totalSwimmingStrokeCount

*Instance Property*

The total stroke count for the workout.

**Availability:** iOS 10.0+ (deprecated 18.0), iPadOS 10.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 3.0+ (deprecated 11.0)

```swift
var totalSwimmingStrokeCount: HKQuantity? { get }
```

## Discussion

This property contains a quantity using count units, or `nil`.

> **Note**
>
>  Provide a total stroke count value whenever the stroke count is relevant to the workout type. In addition, add stroke count samples to a workout using the [`add(_:to:completion:)`](../hkhealthstore/add(__to_completion_)~14943b.md) method. These samples should sum up to the total stroke count, while providing detailed information about how the intensity changes over the duration of the workout.

## See Also

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the workout’s statistics for the provided quantity type.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
