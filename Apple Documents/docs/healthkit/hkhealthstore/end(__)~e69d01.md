---
title: "end(_:)"
path: /documentation/healthkit/hkhealthstore/end(_:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/end(_:)
kind: method
module: HealthKit
platforms: "watchOS 2.0+ (deprecated 5.0)"
---

# end(_:)

*Instance Method*

Ends a workout session for the current app.

**Availability:** watchOS 2.0+ (deprecated 5.0)

```swift
func end(_ workoutSession: HKWorkoutSession)
```

## Parameters

- `workoutSession`: A currently running workout session. If the session is not running,  the system returns an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) exception.

## Discussion

This method returns immediately; however, the work is performed asynchronously on an anonymous serial background queue. If successful, the session’s state transitions to [`HKWorkoutSessionState.ended`](../hkworkoutsessionstate/ended.md), and the system calls the session delegate’s [`workoutSession(_:didChangeTo:from:date:)`](../hkworkoutsessiondelegate/workoutsession(__didchangeto_from_date_)~b3725f.md) method.

## See Also

### Deprecated symbols

- [`add(_:to:completion:)`](add(__to_completion_)~14943b.md) — Associates the provided samples with the specified workout. *(deprecated)*
- [`start(_:)`](start(__)~b435bd.md) — Starts a workout session for the current app. *(deprecated)*
