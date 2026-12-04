---
title: "CHHapticEngine.FinishedHandler"
path: /documentation/corehaptics/chhapticengine/finishedhandler
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/finishedhandler
kind: typealias
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.FinishedHandler

*Type Alias*

A type alias for a completion handler to execute after finishing haptic playback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
typealias FinishedHandler = ((any Error)?) -> CHHapticEngine.FinishedAction
```

## See Also

### Monitoring Finished Playback

- [`notifyWhenPlayersFinished(finishedHandler:)`](notifywhenplayersfinished(finishedhandler_)~0f0fc3.md) — Notifies you when all haptic pattern players have finished playing their haptic patterns.
- [`CHHapticEngine.FinishedAction`](finishedaction.md) — Possible actions to take after the haptic engine finishes execution.
