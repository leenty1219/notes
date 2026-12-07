---
title: "HKWorkoutActivityType.skatingSports"
path: /documentation/healthkit/hkworkoutactivitytype/skatingsports
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivitytype/skatingsports
kind: case
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutActivityType.skatingSports

*Case*

The constant for skating activities, including ice skating, speed skating, inline skating, and skateboarding.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
case skatingSports
```

## Discussion

HealthKit estimates calories for this activity based on the data from Apple Watch’s sensors. This rate is never lower than the brisk walk burn rate when moving. Calorie calculations differ between indoor and outdoor workouts for this activity.

## See Also

### Snow and ice sports

- [`HKWorkoutActivityType.crossCountrySkiing`](crosscountryskiing.md) — The constant for cross country skiing.
- [`HKWorkoutActivityType.curling`](curling.md) — The constant for curling.
- [`HKWorkoutActivityType.downhillSkiing`](downhillskiing.md) — The constant for downhill skiing.
- [`HKWorkoutActivityType.snowSports`](snowsports.md) — The constant for a variety of snow sports, including sledding, snowmobiling, or building a snowman.
- [`HKWorkoutActivityType.snowboarding`](snowboarding.md) — The constant for snowboarding.
