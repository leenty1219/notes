---
title: "addWorkoutActivity(_:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/addworkoutactivity(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/addworkoutactivity(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# addWorkoutActivity(_:completion:)

*Instance Method*

Adds a workout activity to the workout builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func addWorkoutActivity(_ workoutActivity: HKWorkoutActivity, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addWorkoutActivity(_ workoutActivity: HKWorkoutActivity) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `workoutActivity`: The workout activity to add.
- `completion`: A callback handler that the system calls after adding the workout activity. The system calls the callback handler on an anonymous background queue.

  The callback handler takes the following parameters:

  - **success**: Contains [`true`](../../swift/true.md) if the builder successfully added the activity.
- **error**: If the `success` parameter is [`false`](../../swift/false.md), this parameter contains information about the error; otherwise, it’s `nil`.

## Discussion

You can call this method repeatedly to incrementally add activities to the builder. Calling this method after calling [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) fails with an error.

If you add an [`HKWorkoutActivity`](../hkworkoutactivity.md) object that doesn’t have an [`endDate`](../hkworkoutactivity/enddate.md), you can set the end date by calling [`updateActivity(uuid:end:completion:)`](updateactivity(uuid_end_completion_)~c445a0.md).

## See Also

### Managing workout activities

- [`updateActivity(uuid:adding:completion:)`](updateactivity(uuid_adding_completion_)~830860.md) — Adds metadata to a workout activity that you’ve already added to the workout builder.
- [`updateActivity(uuid:end:completion:)`](updateactivity(uuid_end_completion_)~c445a0.md) — Sets the end date for a workout activity that you’ve already added to the workout builder.
- [`workoutActivities`](workoutactivities.md)
