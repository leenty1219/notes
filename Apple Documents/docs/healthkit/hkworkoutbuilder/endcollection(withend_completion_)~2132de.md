---
title: "endCollection(withEnd:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/endcollection(withend:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/endcollection(withend:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# endCollection(withEnd:completion:)

*Instance Method*

Stops the collection of data, sets the workout’s end date, and deactivates the workout builder.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func endCollection(withEnd endDate: Date, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func endCollection(at endDate: Date) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Ending the workout

- [`endDate`](enddate.md) — The workout’s end date and time.
- [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) — Creates the workout, using the samples and events added to the builder, and saves it to the HealthKit store.
- [`discardWorkout()`](discardworkout().md) — Stops the collection of data and discards the current results without saving the workout.
