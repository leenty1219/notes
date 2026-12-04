---
title: "startDate"
path: /documentation/healthkit/hkworkoutsession/startdate
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/startdate
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# startDate

*Instance Property*

The starting time and date for this workout session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
var startDate: Date? { get }
```

## Discussion

This property is set to `nil` when the workout session is initialized. The system assigns a start date when the session’s state changes to [`HKWorkoutSessionState.running`](../hkworkoutsessionstate/running.md).

## See Also

### Accessing session data

- [`endDate`](enddate.md) — The ending time and date for this workout session.
- [`state`](state.md) — The workout session’s current state.
- [`type`](type.md) — A value that indicates whether the session is a primary session or a mirrored session.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration object that describes this workout.
