---
title: "updateActivity(uuid:adding:completion:)"
path: /documentation/healthkit/hkworkoutbuilder/updateactivity(uuid:adding:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/updateactivity(uuid:adding:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# updateActivity(uuid:adding:completion:)

*Instance Method*

Adds metadata to a workout activity that you’ve already added to the workout builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func updateActivity(uuid UUID: UUID, adding metadata: [String : Any], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func updateActivity(uuid UUID: UUID, adding metadata: [String : Any]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `UUID`: The workout activity’s universally unique identifier (UUID).
- `metadata`: A dictionary containing the metadata keys and values to add to the workout activity.
- `completion`: A callback handler that the system calls after updating the workout activity. The system calls the callback handler on an anonymous background queue.

  The callback handler takes the following parameters:

  - **success**: Contains [`true`](../../swift/true.md) if the builder successfully updates the activity.
- **error**: If the `success` parameter is [`false`](../../swift/false.md), this parameter contains information about the error; otherwise, it’s `nil`.

## Discussion

You can call this method multiple times to incrementally add metadata to the workout activity. The system merges the new metadata with any existing metadata using [`addEntries(from:)`](../../foundation/nsmutabledictionary/addentries(from_)~9a040f.md). Calling this method after calling [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) fails with an error.

## See Also

### Managing workout activities

- [`addWorkoutActivity(_:completion:)`](addworkoutactivity(__completion_)~f206b4.md) — Adds a workout activity to the workout builder.
- [`updateActivity(uuid:end:completion:)`](updateactivity(uuid_end_completion_)~c445a0.md) — Sets the end date for a workout activity that you’ve already added to the workout builder.
- [`workoutActivities`](workoutactivities.md)
