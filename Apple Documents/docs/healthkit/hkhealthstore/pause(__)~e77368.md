---
title: "pause(_:)"
path: /documentation/healthkit/hkhealthstore/pause(_:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/pause(_:)
kind: method
module: HealthKit
platforms: "macOS, watchOS 3.0+ (deprecated 5.0)"
---

# pause(_:)

*Instance Method*

Pauses the provided workout session.

**Availability:** macOS, watchOS 3.0+ (deprecated 5.0)

```swift
func pause(_ workoutSession: HKWorkoutSession)
```

## Parameters

- `workoutSession`: The workout session to pause.

## Discussion

This method pauses the provided session if it is currently running. The workout session’s state transitions to `HKWorkoutSessionStatePaused`, and the system generates an [`HKWorkoutEventType.pause`](../hkworkouteventtype/pause.md) event and passes it to the workout session delegate’s `workoutSession:didGenerateEvent:` method.

## See Also

### Managing workout sessions

- [`workoutSessionMirroringStartHandler`](workoutsessionmirroringstarthandler.md) — A block that the system calls when it starts a mirrored workout session.
- [`startWatchApp(with:completion:)`](startwatchapp(with_completion_)~2f7e24.md) — Launches or wakes the companion watchOS app to create a new workout session.
- [`resumeWorkoutSession(_:)`](resumeworkoutsession(__)~715330.md) — Resumes the provided workout session.
