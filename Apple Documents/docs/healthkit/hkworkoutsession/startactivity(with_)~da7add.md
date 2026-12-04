---
title: "startActivity(with:)"
path: /documentation/healthkit/hkworkoutsession/startactivity(with:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/startactivity(with:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# startActivity(with:)

*Instance Method*

Starts the workout session activity, and sets the start date.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func startActivity(with date: Date?)
```

## Parameters

- `date`: The start date for the workout session.

## See Also

### Related Documentation

- [`HKWorkoutSessionState.running`](../hkworkoutsessionstate/running.md) — The workout session is running.

### Managing the workout

- [`prepare()`](prepare().md) — Prepares the workout session.
- [`pause()`](pause().md) — Pauses the workout session.
- [`resume()`](resume().md) — Resumes the workout session.
- [`stopActivity(with:)`](stopactivity(with_)~63fa5f.md) — Stops the workout session activity, and sets the end date.
- [`end()`](end().md) — Ends the workout session.
