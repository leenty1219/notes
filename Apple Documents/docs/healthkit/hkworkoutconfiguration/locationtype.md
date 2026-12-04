---
title: "locationType"
path: /documentation/healthkit/hkworkoutconfiguration/locationtype
url: https://developer.apple.com/documentation/healthkit/hkworkoutconfiguration/locationtype
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# locationType

*Instance Property*

The workout session’s location.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
var locationType: HKWorkoutSessionLocationType { get set }
```

## Discussion

For a list of possible values, see [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md).

## See Also

### Session settings

- [`activityType`](activitytype.md) — The workout session’s activity type.
- [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md) — A constant indicating whether the workout session takes place indoors or outdoors.
- [`swimmingLocationType`](swimminglocationtype.md) — The workout session’s swimming location.
- [`HKWorkoutSwimmingLocationType`](../hkworkoutswimminglocationtype.md) — The possible locations for swimming.
- [`lapLength`](laplength.md) — The length of the lap for a workout session.
