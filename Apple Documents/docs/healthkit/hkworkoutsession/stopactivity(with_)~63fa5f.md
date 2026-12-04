---
title: "stopActivity(with:)"
path: /documentation/healthkit/hkworkoutsession/stopactivity(with:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/stopactivity(with:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# stopActivity(with:)

*Instance Method*

Stops the workout session activity, and sets the end date.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func stopActivity(with date: Date?)
```

## Parameters

- `date`: The end date for the workout session. This must be equal to or after the start date.

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Related Documentation

- [`HKWorkoutSessionState.stopped`](../hkworkoutsessionstate/stopped.md) — The session has stopped.

### Managing the workout

- [`prepare()`](prepare().md) — Prepares the workout session.
- [`startActivity(with:)`](startactivity(with_)~da7add.md) — Starts the workout session activity, and sets the start date.
- [`pause()`](pause().md) — Pauses the workout session.
- [`resume()`](resume().md) — Resumes the workout session.
- [`end()`](end().md) — Ends the workout session.
