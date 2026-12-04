---
title: "workoutSession(_:didGenerate:)"
path: /documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didgenerate:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsessiondelegate/workoutsession(_:didgenerate:)
kind: method
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# workoutSession(_:didGenerate:)

*Instance Method*

Tells the delegate that the system generated a workout event.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
optional func workoutSession(_ workoutSession: HKWorkoutSession, didGenerate event: HKWorkoutEvent)
```

## Parameters

- `workoutSession`: The workout session associated with the event.
- `event`: The event that the system generated. For a list of possible values, see [`HKWorkoutEvent`](../hkworkoutevent.md).

## Mentioned in

- [Receiving Downhill Skiing and Snowboarding Data](../receiving-downhill-skiing-and-snowboarding-data.md)

## Discussion

You can save the generated events and use them when creating a [`HKWorkout`](../hkworkout.md) object for the session.

## See Also

### Tracking workout sessions

- [`workoutSession(_:didChangeTo:from:date:)`](workoutsession(__didchangeto_from_date_)~b3725f.md) — Tells the delegate that the session’s state changed.
- [`workoutSession(_:didFailWithError:)`](workoutsession(__didfailwitherror_)~be7da0.md) — Tells the delegate that the session failed with an error.
- [`workoutSession(_:didBeginActivityWith:date:)`](workoutsession(__didbeginactivitywith_date_)~483181.md) — Tells the delegate that a new workout session began.
- [`workoutSession(_:didEndActivityWith:date:)`](workoutsession(__didendactivitywith_date_)~2b3ba1.md) — Tells the session that the current workout activity ended.
