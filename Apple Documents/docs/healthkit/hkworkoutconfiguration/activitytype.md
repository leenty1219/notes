---
title: "activityType"
path: /documentation/healthkit/hkworkoutconfiguration/activitytype
url: https://developer.apple.com/documentation/healthkit/hkworkoutconfiguration/activitytype
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# activityType

*Instance Property*

The workout session’s activity type.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
var activityType: HKWorkoutActivityType { get set }
```

## Discussion

For a list of possible values, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).

## See Also

### Session settings

- [`locationType`](locationtype.md) — The workout session’s location.
- [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md) — A constant indicating whether the workout session takes place indoors or outdoors.
- [`swimmingLocationType`](swimminglocationtype.md) — The workout session’s swimming location.
- [`HKWorkoutSwimmingLocationType`](../hkworkoutswimminglocationtype.md) — The possible locations for swimming.
- [`lapLength`](laplength.md) — The length of the lap for a workout session.
