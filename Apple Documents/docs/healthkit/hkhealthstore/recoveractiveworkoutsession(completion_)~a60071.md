---
title: "recoverActiveWorkoutSession(completion:)"
path: /documentation/healthkit/hkhealthstore/recoveractiveworkoutsession(completion:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/recoveractiveworkoutsession(completion:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, watchOS 5.0+"
---

# recoverActiveWorkoutSession(completion:)

*Instance Method*

Recovers an active workout session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, watchOS 5.0+

```swift
func recoverActiveWorkoutSession(completion: @escaping @Sendable (HKWorkoutSession?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, watchOS*

```swift
func recoverActiveWorkoutSession() async throws -> HKWorkoutSession?
```
*Platforms: iOS, iPadOS, Mac Catalyst, watchOS*

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## Discussion

If your app crashes during an active workout session, the system calls your extension delegate’s [`handleActiveWorkoutRecovery()`](../../watchkit/wkextensiondelegate/handleactiveworkoutrecovery().md) method the next time your app launches. To recover the workout session, call [`recoverActiveWorkoutSession(completion:)`](recoveractiveworkoutsession(completion_)~a60071.md) from your extension delegate’s [`handleActiveWorkoutRecovery()`](../../watchkit/wkextensiondelegate/handleactiveworkoutrecovery().md) method. HealthKit then attempts to restore the previous workout session, returning either a new session object or an error to the completion block.

As soon as you receive the session object, you must access its builder and set up your data source and delegates again, as described in [Start a session](../running-workout-sessions.md#Start-a-session).

## See Also

### Managing workouts

- [`splitTotalEnergy(_:start:end:resultsHandler:)`](splittotalenergy(__start_end_resultshandler_)~7f26d0.md) — Calculates the active and resting energy burned based on the total energy burned over the given duration. *(deprecated)*
