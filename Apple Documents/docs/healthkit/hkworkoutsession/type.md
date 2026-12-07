---
title: "type"
path: /documentation/healthkit/hkworkoutsession/type
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/type
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+"
---

# type

*Instance Property*

A value that indicates whether the session is a primary session or a mirrored session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+

```swift
var type: HKWorkoutSessionType { get }
```

## See Also

### Accessing session data

- [`endDate`](enddate.md) — The ending time and date for this workout session.
- [`startDate`](startdate.md) — The starting time and date for this workout session.
- [`state`](state.md) — The workout session’s current state.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration object that describes this workout.
