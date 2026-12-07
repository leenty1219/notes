---
title: "prepare()"
path: /documentation/healthkit/hkworkoutsession/prepare()
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/prepare()
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# prepare()

*Instance Method*

Prepares the workout session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func prepare()
```

## See Also

### Related Documentation

- [`HKWorkoutSessionState.prepared`](../hkworkoutsessionstate/prepared.md) — The session is ready but not yet running.

### Managing the workout

- [`startActivity(with:)`](startactivity(with_)~da7add.md) — Starts the workout session activity, and sets the start date.
- [`pause()`](pause().md) — Pauses the workout session.
- [`resume()`](resume().md) — Resumes the workout session.
- [`stopActivity(with:)`](stopactivity(with_)~63fa5f.md) — Stops the workout session activity, and sets the end date.
- [`end()`](end().md) — Ends the workout session.
