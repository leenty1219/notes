---
title: "delegate"
path: /documentation/healthkit/hkworkoutsession/delegate
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/delegate
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The workout session’s delegate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 2.0+

```swift
weak var delegate: (any HKWorkoutSessionDelegate)? { get set }
```

## Discussion

The delegate receives notifications when a workout session’s state changes or when a workout session fails.

## See Also

### Monitoring the session

- [`HKWorkoutSessionDelegate`](../hkworkoutsessiondelegate.md) — The session delegate protocol that defines an interface for receiving notifications about errors and changes in the workout session’s state.
