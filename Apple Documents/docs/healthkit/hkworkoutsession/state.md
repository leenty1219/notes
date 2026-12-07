---
title: "state"
path: /documentation/healthkit/hkworkoutsession/state
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/state
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# state

*Instance Property*

The workout session’s current state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
var state: HKWorkoutSessionState { get }
```

## Discussion

For a list of possible session states, see [`HKWorkoutSessionState`](../hkworkoutsessionstate.md).

## See Also

### Accessing session data

- [`endDate`](enddate.md) — The ending time and date for this workout session.
- [`startDate`](startdate.md) — The starting time and date for this workout session.
- [`type`](type.md) — A value that indicates whether the session is a primary session or a mirrored session.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration object that describes this workout.
