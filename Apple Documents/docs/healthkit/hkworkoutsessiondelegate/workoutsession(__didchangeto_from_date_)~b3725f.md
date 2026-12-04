---
title: "workoutSession(_:didChangeTo:from:date:)"
path: /documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didchangeto:from:date:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didchangeto:from:date:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.10+, visionOS 1.0+, watchOS 2.0+"
---

# workoutSession(_:didChangeTo:from:date:)

*Instance Method*

Tells the delegate that the session’s state changed.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 10.10+, visionOS 1.0+, watchOS 2.0+

```swift
func workoutSession(_ workoutSession: HKWorkoutSession, didChangeTo toState: HKWorkoutSessionState, from fromState: HKWorkoutSessionState, date: Date)
```

## Parameters

- `workoutSession`: The workout session that changed.
- `toState`: The session’s new state. For a list of possible values, see [`HKWorkoutSessionState`](../hkworkoutsessionstate.md).
- `fromState`: The session’s previous state. For a list of possible values, see [`HKWorkoutSessionState`](../hkworkoutsessionstate.md).
- `date`: A date object indicating when the state change occurred.

## Discussion

If your application is suspended, the delegate receives this call after the application resumes. This means you may receive the notification long after the state changed. Check the `date` parameter to determine when the state change actually occurred.

For a list of possible session states, see [`HKWorkoutSessionState`](../hkworkoutsessionstate.md).

## See Also

### Tracking workout sessions

- [`workoutSession(_:didFailWithError:)`](workoutsession(__didfailwitherror_)~be7da0.md) — Tells the delegate that the session failed with an error.
- [`workoutSession(_:didGenerate:)`](workoutsession(__didgenerate_)~a5575a.md) — Tells the delegate that the system generated a workout event.
- [`workoutSession(_:didBeginActivityWith:date:)`](workoutsession(__didbeginactivitywith_date_)~483181.md) — Tells the delegate that a new workout session began.
- [`workoutSession(_:didEndActivityWith:date:)`](workoutsession(__didendactivitywith_date_)~2b3ba1.md) — Tells the session that the current workout activity ended.
