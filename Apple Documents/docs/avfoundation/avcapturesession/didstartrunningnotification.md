---
title: "didStartRunningNotification"
path: /documentation/avfoundation/avcapturesession/didstartrunningnotification
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/didstartrunningnotification
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# didStartRunningNotification

*Type Property*

A notification the system posts when a capture session starts.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class let didStartRunningNotification: NSNotification.Name
```

## See Also

### Observing session state

- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the capture session is in a running state.
- [`isInterrupted`](isinterrupted.md) — A Boolean value that indicates whether the capture session is in an interrupted state.
- [`didStopRunningNotification`](didstoprunningnotification.md) — A notification the system posts when a capture session stops.
- [`wasInterruptedNotification`](wasinterruptednotification.md) — A notification the system posts when it interrupts a capture session.
- [`interruptionEndedNotification`](interruptionendednotification.md) — A notification the system posts when an interruption to a capture session finishes.
- [`runtimeErrorNotification`](runtimeerrornotification.md) — A notification the system posts when an error occurs during a capture session.
