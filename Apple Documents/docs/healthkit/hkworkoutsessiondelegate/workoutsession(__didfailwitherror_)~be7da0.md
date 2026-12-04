---
title: "workoutSession(_:didFailWithError:)"
path: /documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didfailwitherror:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didfailwitherror:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# workoutSession(_:didFailWithError:)

*Instance Method*

Tells the delegate that the session failed with an error.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
func workoutSession(_ workoutSession: HKWorkoutSession, didFailWithError error: any Error)
```

## Parameters

- `workoutSession`: The workout session that failed.
- `error`: An error object describing the failure.

## Discussion

When the state of the workout session changes due to an error, HealthKit always calls this method before calling the [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) method.

For example, if a second app starts a workout session, HealthKit calls the current session’s [`workoutSession(_:didFailWithError:)`](workoutsession(__didfailwitherror_)~be7da0.md) method. Next, it changes current session’s state to the [`HKWorkoutSessionState.ended`](../hkworkoutsessionstate/ended.md) value. Finally, HealthKit calls the current session’s [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) method.

## See Also

### Tracking workout sessions

- [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) — Tells the delegate that the session’s state changed.
- [`workoutSession(_:didGenerate:)`](workoutsession(__didgenerate_)~a5575a.md) — Tells the delegate that the system generated a workout event.
- [`workoutSession(_:didBeginActivityWith:date:)`](workoutsession(__didbeginactivitywith_date_)~483181.md) — Tells the delegate that a new workout session began.
- [`workoutSession(_:didEndActivityWith:date:)`](workoutsession(__didendactivitywith_date_)~2b3ba1.md) — Tells the session that the current workout activity ended.
