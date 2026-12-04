---
title: "start(_:)"
path: /documentation/healthkit/hkhealthstore/start(_:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/start(_:)
kind: method
module: HealthKit
platforms: "watchOS 2.0+ (deprecated 5.0)"
---

# start(_:)

*Instance Method*

Starts a workout session for the current app.

**Availability:** watchOS 2.0+ (deprecated 5.0)

```swift
func start(_ workoutSession: HKWorkoutSession)
```

## Parameters

- `workoutSession`: The workout session to start. You cannot restart a workout session that has stopped. If you pass in a session that is running or has stopped, the system returns an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) exception.

## Discussion

Workout sessions allow apps to run in the foreground. The current Foreground App appears when the user wakes the watch. Additionally, Apple Watch sets its sensors based on the workout activity and location types for more accurate measurements and better performance.

Apple Watch can only run one workout session at a time. If a second workout is started while your workout is running, your [`HKWorkoutSessionDelegate`](../hkworkoutsessiondelegate.md) object receives an HKErrorAnotherWorkoutSession error, and your session ends.

This method returns immediately, however the work is performed asynchronously on an anonymous serial background queue. If successful, the session’s state transitions to [`HKWorkoutSessionState.running`](../hkworkoutsessionstate/running.md), and the system calls the session delegate’s [`workoutSession(_:didChangeTo:from:date:)`](../hkworkoutsessiondelegate/workoutsession(__didchangeto_from_date_)~b3725f.md) method.

## See Also

### Deprecated symbols

- [`add(_:to:completion:)`](add(__to_completion_)~14943b.md) — Associates the provided samples with the specified workout. *(deprecated)*
- [`end(_:)`](end(__)~e69d01.md) — Ends a workout session for the current app. *(deprecated)*
