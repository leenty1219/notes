---
title: "HKWorkoutSessionState"
path: /documentation/healthkit/hkworkoutsessionstate
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessionstate
kind: enum
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# HKWorkoutSessionState

*Enumeration*

A workout session’s state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
enum HKWorkoutSessionState
```

## Topics

### Session states

- [`HKWorkoutSessionState.notStarted`](hkworkoutsessionstate/notstarted.md) — The workout session has not started.
- [`HKWorkoutSessionState.prepared`](hkworkoutsessionstate/prepared.md) — The session is ready but not yet running.
- [`HKWorkoutSessionState.running`](hkworkoutsessionstate/running.md) — The workout session is running.
- [`HKWorkoutSessionState.paused`](hkworkoutsessionstate/paused.md) — The workout session has paused.
- [`HKWorkoutSessionState.stopped`](hkworkoutsessionstate/stopped.md) — The session has stopped.
- [`HKWorkoutSessionState.ended`](hkworkoutsessionstate/ended.md) — The workout session has ended.

### Initializers

- [`init(rawValue:)`](hkworkoutsessionstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutSession`](hkworkoutsession.md) — A session that tracks a person’s workout.
- [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) — An object that contains configuration information about a workout session.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
- [`HKLiveWorkoutDataSource`](hkliveworkoutdatasource.md) — A data source that automatically provides live data from an active workout session.
