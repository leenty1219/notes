---
title: "HKWorkoutEventType.motionResumed"
path: /documentation/healthkit/hkworkouteventtype/motionresumed
url: https://developer.apple.com/documentation/healthkit/hkworkouteventtype/motionresumed
kind: case
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKWorkoutEventType.motionResumed

*Case*

A constant indicating that the system has automatically resumed a workout session.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
case motionResumed
```

## Mentioned in

- [Receiving Downhill Skiing and Snowboarding Data](../receiving-downhill-skiing-and-snowboarding-data.md)

## Discussion

If the system has automatically paused a running workout session, it also generates a motion resumed event when the user starts moving again.

## See Also

### Events

- [`HKWorkoutEventType.pause`](pause.md) — A constant indicating that the workout has paused.
- [`HKWorkoutEventType.resume`](resume.md) — A constant indicating that the workout has resumed.
- [`HKWorkoutEventType.motionPaused`](motionpaused.md) — A constant indicating that the system has automatically paused a workout session.
- [`HKWorkoutEventType.pauseOrResumeRequest`](pauseorresumerequest.md) — A constant indicating that the user has requested a pause or resume.
- [`HKWorkoutEventType.lap`](lap.md) — A constant indicating a lap.
- [`HKWorkoutEventType.segment`](segment.md) — A constant indicating a period of time of interest during a workout.
- [`HKWorkoutEventType.marker`](marker.md) — A constant indicating a point of interest during a workout session.
