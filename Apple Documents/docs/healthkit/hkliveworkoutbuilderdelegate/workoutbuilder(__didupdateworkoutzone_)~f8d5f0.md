---
title: "workoutBuilder(_:didUpdateWorkoutZone:)"
path: /documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didupdateworkoutzone:)
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutbuilderdelegate/workoutbuilder(_:didupdateworkoutzone:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS, watchOS 27.0+"
---

# workoutBuilder(_:didUpdateWorkoutZone:)

*Instance Method*

Tells the delegate that the person changed zones during the workout.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS, watchOS 27.0+

```swift
optional func workoutBuilder(_ workoutBuilder: HKLiveWorkoutBuilder, didUpdateWorkoutZone zoneUpdate: HKLiveWorkoutZoneUpdate)
```

## Parameters

- `workoutBuilder`: The live workout builder instance.
- `zoneUpdate`: Details about the zone transition and current state.

## Mentioned in

- [Accessing workout zone data](../accessing-workout-zone-data.md)

## Discussion

The system calls this method when the person moves between zones. Use this method to update your app’s interface to reflect the current zone or to provide feedback about zone changes.
