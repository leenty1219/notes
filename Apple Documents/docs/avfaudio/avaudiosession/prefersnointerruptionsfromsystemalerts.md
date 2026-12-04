---
title: "prefersNoInterruptionsFromSystemAlerts"
path: /documentation/avfaudio/avaudiosession/prefersnointerruptionsfromsystemalerts
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/prefersnointerruptionsfromsystemalerts
kind: property
module: AVFAudio
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, tvOS 14.5+, visionOS 1.0+, watchOS 7.3+"
---

# prefersNoInterruptionsFromSystemAlerts

*Instance Property*

A Boolean value that indicates a preference for not interrupting the session with system alerts.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, tvOS 14.5+, visionOS 1.0+, watchOS 7.3+

```swift
var prefersNoInterruptionsFromSystemAlerts: Bool { get }
```

## See Also

### Handling interruptions

- [`setPrefersNoInterruptionsFromSystemAlerts(_:)`](setprefersnointerruptionsfromsystemalerts(__)~936424.md) — Sets the preference for not interrupting the audio session with system alerts.
- [`prefersInterruptionOnRouteDisconnect`](prefersinterruptiononroutedisconnect.md) — A Boolean value that indicates whether the system interrupts the audio session when the active route disconnects.
- [`setPrefersInterruptionOnRouteDisconnect(_:)`](setprefersinterruptiononroutedisconnect(__)~63931c.md) — Sets a preference to interrupt the audio session when the active route disconnects.
- [`interruptionNotification`](interruptionnotification.md) — A notification the system posts when an audio interruption occurs.
