---
title: "workoutEvents"
path: /documentation/healthkit/hkworkoutbuilder/workoutevents
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/workoutevents
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# workoutEvents

*Instance Property*

The list of events added to the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
var workoutEvents: [HKWorkoutEvent] { get }
```

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Adding events to the workout

- [`addWorkoutEvents(_:completion:)`](addworkoutevents(__completion_)~05d811.md) — Adds a workout event to the builder.
