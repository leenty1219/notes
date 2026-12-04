---
title: "updateActivity(uuid:end:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/updateactivity(uuid:end:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/updateactivity(uuid:end:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# updateActivity(uuid:end:completion:)

*Instance Method*

Sets the end date for a workout activity that you’ve already added to the workout builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func updateActivity(uuid UUID: UUID, end endDate: Date, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func updateActivity(uuid UUID: UUID, end endDate: Date) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `UUID`: The workout activity’s universally unique identifier (UUID).
- `endDate`: The end date and time for the workout activity.
- `completion`: A callback handler that the system calls after updating the workout activity. The system calls the callback handler on an anonymous background queue.

  The callback handler takes the following parameters:

  - **success**: Contains [`true`](../../swift/true.md) if the builder successfully updates the activity.
- **error**: If the `success` parameter is [`false`](../../swift/false.md), this parameter contains information about the error; otherwise, it’s `nil`.

## Discussion

Calling this method after calling [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) fails with an error.

## See Also

### Managing workout activities

- [`addWorkoutActivity(_:completion:)`](addworkoutactivity(__completion_)~f206b4.md) — Adds a workout activity to the workout builder.
- [`updateActivity(uuid:adding:completion:)`](updateactivity(uuid_adding_completion_)~830860.md) — Adds metadata to a workout activity that you’ve already added to the workout builder.
- [`workoutActivities`](workoutactivities.md)
