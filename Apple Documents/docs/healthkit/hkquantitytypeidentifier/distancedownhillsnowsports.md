---
title: "distanceDownhillSnowSports"
path: /documentation/healthkit/hkquantitytypeidentifier/distancedownhillsnowsports
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/distancedownhillsnowsports
kind: property
module: HealthKit
platforms: "iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.2+"
---

# distanceDownhillSnowSports

*Type Property*

A quantity sample type that measures the distance the user has traveled while skiing or snowboarding.

**Availability:** iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.2+

```swift
static let distanceDownhillSnowSports: HKQuantityTypeIdentifier
```

## Mentioned in

- [Receiving Downhill Skiing and Snowboarding Data](../receiving-downhill-skiing-and-snowboarding-data.md)

## Discussion

These samples use length units (described in [`HKUnit`](../hkunit.md)) and measure cumulative values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)). During downhill skiing workouts, the system automatically records distance samples on Apple Watch.

## See Also

### Activity

- [`stepCount`](stepcount.md) — A quantity sample type that measures the number of steps the user has taken.
- [`distanceWalkingRunning`](distancewalkingrunning.md) — A quantity sample type that measures the distance the user has moved by walking or running.
- [`runningSpeed`](runningspeed.md) — A quantity sample type that measures the runner’s speed.
- [`runningStrideLength`](runningstridelength.md) — A quantity sample type that measures the distance covered by a single step while running.
- [`runningPower`](runningpower.md) — A quantity sample type that measures the rate of work required for the runner to maintain their speed.
- [`runningGroundContactTime`](runninggroundcontacttime.md) — A quantity sample type that measures the amount of time the runner’s foot is in contact with the ground while running.
- [`runningVerticalOscillation`](runningverticaloscillation.md) — A quantity sample type measuring pelvis vertical range of motion during a single running stride.
- [`distanceCycling`](distancecycling.md) — A quantity sample type that measures the distance the user has moved by cycling.
- [`pushCount`](pushcount.md) — A quantity sample type that measures the number of pushes that the user has performed while using a wheelchair.
- [`distanceWheelchair`](distancewheelchair.md) — A quantity sample type that measures the distance the user has moved using a wheelchair.
- [`swimmingStrokeCount`](swimmingstrokecount.md) — A quantity sample type that measures the number of strokes performed while swimming.
- [`distanceSwimming`](distanceswimming.md) — A quantity sample type that measures the distance the user has moved while swimming.
- [`basalEnergyBurned`](basalenergyburned.md) — A quantity sample type that measures the resting energy burned by the user.
- [`activeEnergyBurned`](activeenergyburned.md) — A quantity sample type that measures the amount of active energy the user has burned.
- [`flightsClimbed`](flightsclimbed.md) — A quantity sample type that measures the number flights of stairs that the user has climbed.
