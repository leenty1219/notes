---
title: "addWorkoutEvents(_:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/addworkoutevents(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/addworkoutevents(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# addWorkoutEvents(_:completion:)

*Instance Method*

Adds a workout event to the builder.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func addWorkoutEvents(_ workoutEvents: [HKWorkoutEvent], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addWorkoutEvents(_ workoutEvents: [HKWorkoutEvent]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Adding events to the workout

- [`workoutEvents`](workoutevents.md) — The list of events added to the workout.
