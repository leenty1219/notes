---
title: "statistics(for:)"
path: /documentation/healthkit/hkworkout/statistics(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkout/statistics(for:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# statistics(for:)

*Instance Method*

Returns the workout’s statistics for the provided quantity type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func statistics(for quantityType: HKQuantityType) -> HKStatistics?
```

## Parameters

- `quantityType`: The type of [`HKQuantitySample`](../hkquantitysample.md) objects used to calculate the statistics.

## Discussion

HealthKit calculates an [`HKStatistics`](../hkstatistics.md) object based on the [`HKQuantitySample`](../hkquantitysample.md) objects associated with the workout that also match the specified [`HKQuantityType`](../hkquantitytype.md).

If there are no matching quantity values, this method returns `nil`.

## See Also

### Accessing workout data

- [`duration`](duration.md) — The workout’s duration.
- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`workoutActivities`](workoutactivities.md)
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`totalFlightsClimbed`](totalflightsclimbed.md) — The total number of flights of stairs climbed during the workout. *(deprecated)*
- [`totalSwimmingStrokeCount`](totalswimmingstrokecount.md) — The total stroke count for the workout. *(deprecated)*
