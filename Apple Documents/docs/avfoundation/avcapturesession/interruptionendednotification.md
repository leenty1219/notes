---
title: "interruptionEndedNotification"
path: /documentation/avfoundation/avcapturesession/interruptionendednotification
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/interruptionendednotification
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+"
---

# interruptionEndedNotification

*Type Property*

A notification the system posts when an interruption to a capture session finishes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+

```swift
class let interruptionEndedNotification: NSNotification.Name
```

## See Also

### Observing session state

- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the capture session is in a running state.
- [`isInterrupted`](isinterrupted.md) — A Boolean value that indicates whether the capture session is in an interrupted state.
- [`didStartRunningNotification`](didstartrunningnotification.md) — A notification the system posts when a capture session starts.
- [`didStopRunningNotification`](didstoprunningnotification.md) — A notification the system posts when a capture session stops.
- [`wasInterruptedNotification`](wasinterruptednotification.md) — A notification the system posts when it interrupts a capture session.
- [`runtimeErrorNotification`](runtimeerrornotification.md) — A notification the system posts when an error occurs during a capture session.
