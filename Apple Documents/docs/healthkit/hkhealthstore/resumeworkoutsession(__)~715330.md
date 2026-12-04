---
title: "resumeWorkoutSession(_:)"
path: /documentation/healthkit/hkhealthstore/resumeworkoutsession(_:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/resumeworkoutsession(_:)
kind: method
module: HealthKit
platforms: "macOS, watchOS 3.0+ (deprecated 5.0)"
---

# resumeWorkoutSession(_:)

*Instance Method*

Resumes the provided workout session.

**Availability:** macOS, watchOS 3.0+ (deprecated 5.0)

```swift
func resumeWorkoutSession(_ workoutSession: HKWorkoutSession)
```

## Parameters

- `workoutSession`: The workout session to resume.

## Discussion

This method resumes the provided session if it is currently paused. The workout session’s state transitions to [`HKWorkoutSessionState.running`](../hkworkoutsessionstate/running.md), and the system generates an [`HKWorkoutEventType.resume`](../hkworkouteventtype/resume.md) event and passes it to the workout session delegate’s `workoutSession:didGenerateEvent:` method.

## See Also

### Managing workout sessions

- [`workoutSessionMirroringStartHandler`](workoutsessionmirroringstarthandler.md) — A block that the system calls when it starts a mirrored workout session.
- [`startWatchApp(with:completion:)`](startwatchapp(with_completion_)~2f7e24.md) — Launches or wakes the companion watchOS app to create a new workout session.
- [`pause(_:)`](pause(__)~e77368.md) — Pauses the provided workout session.
