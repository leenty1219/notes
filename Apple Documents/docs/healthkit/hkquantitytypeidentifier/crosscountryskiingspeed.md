---
title: "crossCountrySkiingSpeed"
path: /documentation/healthkit/hkquantitytypeidentifier/crosscountryskiingspeed
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/crosscountryskiingspeed
kind: property
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# crossCountrySkiingSpeed

*Type Property*

A quantity sample type that measures how fast you are traveling while cross country skiing.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
static let crossCountrySkiingSpeed: HKQuantityTypeIdentifier
```

## Discussion

These samples use distance per time units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)). During outdoor cross country skiing workouts, the system automatically records distance samples on Apple Watch.

## See Also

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
