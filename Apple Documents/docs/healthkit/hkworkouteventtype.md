---
title: "HKWorkoutEventType"
path: /documentation/healthkit/hkworkouteventtype
url: https://developer.apple.com/documentation/healthkit/hkworkouteventtype
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutEventType

*Enumeration*

Constants that represent events occurring during a workout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKWorkoutEventType
```

## Topics

### Events

- [`HKWorkoutEventType.pause`](hkworkouteventtype/pause.md) — A constant indicating that the workout has paused.
- [`HKWorkoutEventType.resume`](hkworkouteventtype/resume.md) — A constant indicating that the workout has resumed.
- [`HKWorkoutEventType.motionPaused`](hkworkouteventtype/motionpaused.md) — A constant indicating that the system has automatically paused a workout session.
- [`HKWorkoutEventType.motionResumed`](hkworkouteventtype/motionresumed.md) — A constant indicating that the system has automatically resumed a workout session.
- [`HKWorkoutEventType.pauseOrResumeRequest`](hkworkouteventtype/pauseorresumerequest.md) — A constant indicating that the user has requested a pause or resume.
- [`HKWorkoutEventType.lap`](hkworkouteventtype/lap.md) — A constant indicating a lap.
- [`HKWorkoutEventType.segment`](hkworkouteventtype/segment.md) — A constant indicating a period of time of interest during a workout.
- [`HKWorkoutEventType.marker`](hkworkouteventtype/marker.md) — A constant indicating a point of interest during a workout session.

### Initializers

- [`init(rawValue:)`](hkworkouteventtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
