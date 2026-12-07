---
title: "workoutSession(_:didBeginActivityWith:date:)"
path: /documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didbeginactivitywith:date:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didbeginactivitywith:date:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# workoutSession(_:didBeginActivityWith:date:)

*Instance Method*

Tells the delegate that a new workout session began.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
optional func workoutSession(_ workoutSession: HKWorkoutSession, didBeginActivityWith workoutConfiguration: HKWorkoutConfiguration, date: Date)
```

## Parameters

- `workoutSession`: The workout session that receives the new activity.
- `workoutConfiguration`: The workout configuration object for the new activity.
- `date`: The activity’s start date and time.

## See Also

### Tracking workout sessions

- [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) — Tells the delegate that the session’s state changed.
- [`workoutSession(_:didFailWithError:)`](workoutsession(__didfailwitherror_)~be7da0.md) — Tells the delegate that the session failed with an error.
- [`workoutSession(_:didGenerate:)`](workoutsession(__didgenerate_)~a5575a.md) — Tells the delegate that the system generated a workout event.
- [`workoutSession(_:didEndActivityWith:date:)`](workoutsession(__didendactivitywith_date_)~2b3ba1.md) — Tells the session that the current workout activity ended.
