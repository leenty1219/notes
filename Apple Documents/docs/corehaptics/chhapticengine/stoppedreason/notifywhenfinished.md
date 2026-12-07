---
title: "CHHapticEngine.StoppedReason.notifyWhenFinished"
path: /documentation/corehaptics/chhapticengine/stoppedreason/notifywhenfinished
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedreason/notifywhenfinished
kind: case
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.StoppedReason.notifyWhenFinished

*Case*

You’ve asked the system to notify you when it shuts down the engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
case notifyWhenFinished
```

## Discussion

Restart the engine before starting another pattern player.

## See Also

### Stopped Reasons

- [`CHHapticEngine.StoppedReason.audioSessionInterrupt`](audiosessioninterrupt.md) — The system interrupted the audio session.
- [`CHHapticEngine.StoppedReason.applicationSuspended`](applicationsuspended.md) — The system suspended your app.
- [`CHHapticEngine.StoppedReason.engineDestroyed`](enginedestroyed.md) — The system destroyed the engine.
- [`CHHapticEngine.StoppedReason.gameControllerDisconnect`](gamecontrollerdisconnect.md) — The engine stopped because the associated game controller disconnected from the device.
- [`CHHapticEngine.StoppedReason.idleTimeout`](idletimeout.md) — The engine shut down because you’ve enabled automatic shutdown, and the engine reached its idle timeout.
- [`CHHapticEngine.StoppedReason.systemError`](systemerror.md) — A system error stopped the engine.
