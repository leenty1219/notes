---
title: "workoutConfiguration"
path: /documentation/healthkit/hkworkoutsession/workoutconfiguration
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/workoutconfiguration
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 3.0+"
---

# workoutConfiguration

*Instance Property*

The configuration object that describes this workout.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var workoutConfiguration: HKWorkoutConfiguration { get }
```

## Discussion

Returns a copy of the configuration object passed to [`init(configuration:)`](init(configuration_)~7890ba.md) when instantiating the workout session. Changes made to the returned value have no affect on the workout session.

## See Also

### Accessing session data

- [`endDate`](enddate.md) — The ending time and date for this workout session.
- [`startDate`](startdate.md) — The starting time and date for this workout session.
- [`state`](state.md) — The workout session’s current state.
- [`type`](type.md) — A value that indicates whether the session is a primary session or a mirrored session.
