---
title: "notifyWhenPlayersFinished(finishedHandler:)"
path: /documentation/corehaptics/chhapticengine/notifywhenplayersfinished(finishedhandler:)
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/notifywhenplayersfinished(finishedhandler:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# notifyWhenPlayersFinished(finishedHandler:)

*Instance Method*

Notifies you when all haptic pattern players have finished playing their haptic patterns.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func notifyWhenPlayersFinished(finishedHandler: @escaping CHHapticEngine.FinishedHandler)
```

## Parameters

- `finishedHandler`: A closure to execute when all players have finished playback.

## See Also

### Monitoring Finished Playback

- [`CHHapticEngine.FinishedHandler`](finishedhandler.md) — A type alias for a completion handler to execute after finishing haptic playback.
- [`CHHapticEngine.FinishedAction`](finishedaction.md) — Possible actions to take after the haptic engine finishes execution.
