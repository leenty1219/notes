---
title: "workoutActivities"
path: /documentation/healthkit/hkworkoutbuilder/workoutactivities
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/workoutactivities
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# workoutActivities

*Instance Property*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var workoutActivities: [HKWorkoutActivity] { get }
```

## See Also

### Managing workout activities

- [`addWorkoutActivity(_:completion:)`](addworkoutactivity(__completion_)~f206b4.md) — Adds a workout activity to the workout builder.
- [`updateActivity(uuid:adding:completion:)`](updateactivity(uuid_adding_completion_)~830860.md) — Adds metadata to a workout activity that you’ve already added to the workout builder.
- [`updateActivity(uuid:end:completion:)`](updateactivity(uuid_end_completion_)~c445a0.md) — Sets the end date for a workout activity that you’ve already added to the workout builder.
