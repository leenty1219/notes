---
title: "workoutSessionMirroringStartHandler"
path: /documentation/healthkit/hkhealthstore/workoutsessionmirroringstarthandler
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/workoutsessionmirroringstarthandler
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+"
---

# workoutSessionMirroringStartHandler

*Instance Property*

A block that the system calls when it starts a mirrored workout session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 10.0+

```swift
var workoutSessionMirroringStartHandler: (@Sendable (HKWorkoutSession) -> Void)? { get set }
```

## Discussion

The system calls this block on the companion iPhone when someone starts a mirrored workout on Apple Watch. If your iOS app isn’t active, the system launches it in the background.

```swift
// The HealthKit store calls this closure when Apple Watch starts a remote session.
store.workoutSessionMirroringStartHandler = { mirroredSession in
    // Reset the health data.
    self.data = HealthData()

    // Save a reference to the workout session.
    self.session = mirroredSession
    logger.debug("*** A session started on the companion Apple Watch. ***")
}
```

To ensure that your app can always catch incoming mirrored workout sessions, assign this property as soon as your app launches.

> **Important**
>
>  Your app may receive multiple calls to [`workoutSessionMirroringStartHandler`](workoutsessionmirroringstarthandler.md). If iPhone and Apple Watch lose their connection in the middle of a workout session, Apple Watch automatically tries to reconnect. Each call has its own [`HKWorkoutSession`](../hkworkoutsession.md) instance.

The system calls this block from an arbitrary background queue.

## See Also

### Managing workout sessions

- [`startWatchApp(with:completion:)`](startwatchapp(with_completion_)~2f7e24.md) — Launches or wakes the companion watchOS app to create a new workout session.
- [`pause(_:)`](pause(__)~e77368.md) — Pauses the provided workout session.
- [`resumeWorkoutSession(_:)`](resumeworkoutsession(__)~715330.md) — Resumes the provided workout session.
