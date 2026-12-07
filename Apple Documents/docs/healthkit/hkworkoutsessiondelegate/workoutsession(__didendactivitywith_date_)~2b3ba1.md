---
title: "workoutSession(_:didEndActivityWith:date:)"
path: /documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didendactivitywith:date:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didendactivitywith:date:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# workoutSession(_:didEndActivityWith:date:)

*Instance Method*

Tells the session that the current workout activity ended.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
optional func workoutSession(_ workoutSession: HKWorkoutSession, didEndActivityWith workoutConfiguration: HKWorkoutConfiguration, date: Date)
```

## Parameters

- `workoutSession`: The workout session for the activity that just ended.
- `workoutConfiguration`: The workout configuration object for the activity.
- `date`: The end date and time for the activity.

## See Also

### Tracking workout sessions

- [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) — Tells the delegate that the session’s state changed.
- [`workoutSession(_:didFailWithError:)`](workoutsession(__didfailwitherror_)~be7da0.md) — Tells the delegate that the session failed with an error.
- [`workoutSession(_:didGenerate:)`](workoutsession(__didgenerate_)~a5575a.md) — Tells the delegate that the system generated a workout event.
- [`workoutSession(_:didBeginActivityWith:date:)`](workoutsession(__didbeginactivitywith_date_)~483181.md) — Tells the delegate that a new workout session began.
