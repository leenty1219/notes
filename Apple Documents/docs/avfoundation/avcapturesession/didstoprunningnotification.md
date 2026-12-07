---
title: "didStopRunningNotification"
path: /documentation/avfoundation/avcapturesession/didstoprunningnotification
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/didstoprunningnotification
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# didStopRunningNotification

*Type Property*

A notification the system posts when a capture session stops.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
class let didStopRunningNotification: NSNotification.Name
```

## See Also

### Observing session state

- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the capture session is in a running state.
- [`isInterrupted`](isinterrupted.md) — A Boolean value that indicates whether the capture session is in an interrupted state.
- [`didStartRunningNotification`](didstartrunningnotification.md) — A notification the system posts when a capture session starts.
- [`wasInterruptedNotification`](wasinterruptednotification.md) — A notification the system posts when it interrupts a capture session.
- [`interruptionEndedNotification`](interruptionendednotification.md) — A notification the system posts when an interruption to a capture session finishes.
- [`runtimeErrorNotification`](runtimeerrornotification.md) — A notification the system posts when an error occurs during a capture session.
