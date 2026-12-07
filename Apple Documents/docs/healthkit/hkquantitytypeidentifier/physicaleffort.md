---
title: "physicalEffort"
path: /documentation/healthkit/hkquantitytypeidentifier/physicaleffort
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/physicaleffort
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+"
---

# physicalEffort

*Type Property*

A quantity sample type that measures the estimated amount of energy being used to perform a task excluding other factors such as temperature, altitude, or heart rate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let physicalEffort: HKQuantityTypeIdentifier
```

## Discussion

These samples use power in Metabolic Equivalent of Task (METs) units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)). Physical effort is estimated and recorded automatically by Apple Watch.

## See Also

### Related Documentation

- [`HKMetadataKeyAverageMETs`](../hkmetadatakeyaveragemets.md) — A key that indicates the average Metabolic Equivalent of Task (METs) during a workout.

### Activity

- [`stepCount`](stepcount.md) — A quantity sample type that measures the number of steps the user has taken.
- [`distanceWalkingRunning`](distancewalkingrunning.md) — A quantity sample type that measures the distance the user has moved by walking or running.
- [`runningGroundContactTime`](runninggroundcontacttime.md) — A quantity sample type that measures the amount of time the runner’s foot is in contact with the ground while running.
- [`runningPower`](runningpower.md) — A quantity sample type that measures the rate of work required for the runner to maintain their speed.
- [`runningSpeed`](runningspeed.md) — A quantity sample type that measures the runner’s speed.
- [`runningStrideLength`](runningstridelength.md) — A quantity sample type that measures the distance covered by a single step while running.
- [`runningVerticalOscillation`](runningverticaloscillation.md) — A quantity sample type measuring pelvis vertical range of motion during a single running stride.
- [`distanceCycling`](distancecycling.md) — A quantity sample type that measures the distance the user has moved by cycling.
- [`pushCount`](pushcount.md) — A quantity sample type that measures the number of pushes that the user has performed while using a wheelchair.
- [`distanceWheelchair`](distancewheelchair.md) — A quantity sample type that measures the distance the user has moved using a wheelchair.
- [`swimmingStrokeCount`](swimmingstrokecount.md) — A quantity sample type that measures the number of strokes performed while swimming.
- [`distanceSwimming`](distanceswimming.md) — A quantity sample type that measures the distance the user has moved while swimming.
- [`distanceDownhillSnowSports`](distancedownhillsnowsports.md) — A quantity sample type that measures the distance the user has traveled while skiing or snowboarding.
- [`basalEnergyBurned`](basalenergyburned.md) — A quantity sample type that measures the resting energy burned by the user.
- [`activeEnergyBurned`](activeenergyburned.md) — A quantity sample type that measures the amount of active energy the user has burned.
