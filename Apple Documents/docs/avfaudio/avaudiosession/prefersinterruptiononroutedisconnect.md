---
title: "prefersInterruptionOnRouteDisconnect"
path: /documentation/avfaudio/avaudiosession/prefersinterruptiononroutedisconnect
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/prefersinterruptiononroutedisconnect
kind: property
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# prefersInterruptionOnRouteDisconnect

*Instance Property*

A Boolean value that indicates whether the system interrupts the audio session when the active route disconnects.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var prefersInterruptionOnRouteDisconnect: Bool { get }
```

## Discussion

The default value is [`true`](../../swift/true.md).

## See Also

### Handling interruptions

- [`prefersNoInterruptionsFromSystemAlerts`](prefersnointerruptionsfromsystemalerts.md) — A Boolean value that indicates a preference for not interrupting the session with system alerts.
- [`setPrefersNoInterruptionsFromSystemAlerts(_:)`](setprefersnointerruptionsfromsystemalerts(__)~936424.md) — Sets the preference for not interrupting the audio session with system alerts.
- [`setPrefersInterruptionOnRouteDisconnect(_:)`](setprefersinterruptiononroutedisconnect(__)~63931c.md) — Sets a preference to interrupt the audio session when the active route disconnects.
- [`interruptionNotification`](interruptionnotification.md) — A notification the system posts when an audio interruption occurs.
