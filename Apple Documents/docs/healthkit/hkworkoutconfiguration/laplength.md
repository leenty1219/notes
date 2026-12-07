---
title: "lapLength"
path: /documentation/healthkit/hkworkoutconfiguration/laplength
url: https://developer.apple.com/documentation/healthkit/hkworkoutconfiguration/laplength
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# lapLength

*Instance Property*

The length of the lap for a workout session.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var lapLength: HKQuantity? { get set }
```

## See Also

### Session settings

- [`activityType`](activitytype.md) — The workout session’s activity type.
- [`locationType`](locationtype.md) — The workout session’s location.
- [`HKWorkoutSessionLocationType`](../hkworkoutsessionlocationtype.md) — A constant indicating whether the workout session takes place indoors or outdoors.
- [`swimmingLocationType`](swimminglocationtype.md) — The workout session’s swimming location.
- [`HKWorkoutSwimmingLocationType`](../hkworkoutswimminglocationtype.md) — The possible locations for swimming.
