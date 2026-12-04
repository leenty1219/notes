---
title: "isInterrupted"
path: /documentation/avfoundation/avcapturesession/isinterrupted
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/isinterrupted
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# isInterrupted

*Instance Property*

A Boolean value that indicates whether the capture session is in an interrupted state.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var isInterrupted: Bool { get }
```

## Discussion

This property is key-value observable.

## See Also

### Observing session state

- [`isRunning`](isrunning.md) — A Boolean value that indicates whether the capture session is in a running state.
- [`didStartRunningNotification`](didstartrunningnotification.md) — A notification the system posts when a capture session starts.
- [`didStopRunningNotification`](didstoprunningnotification.md) — A notification the system posts when a capture session stops.
- [`wasInterruptedNotification`](wasinterruptednotification.md) — A notification the system posts when it interrupts a capture session.
- [`interruptionEndedNotification`](interruptionendednotification.md) — A notification the system posts when an interruption to a capture session finishes.
- [`runtimeErrorNotification`](runtimeerrornotification.md) — A notification the system posts when an error occurs during a capture session.
