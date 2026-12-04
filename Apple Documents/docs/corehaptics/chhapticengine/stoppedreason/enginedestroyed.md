---
title: "CHHapticEngine.StoppedReason.engineDestroyed"
path: /documentation/corehaptics/chhapticengine/stoppedreason/enginedestroyed
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedreason/enginedestroyed
kind: case
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.StoppedReason.engineDestroyed

*Case*

The system destroyed the engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
case engineDestroyed
```

## Discussion

This reason typically indicates a programming error. Maintain a strong reference to the engine to for as long as you need to execute haptics.

## See Also

### Stopped Reasons

- [`CHHapticEngine.StoppedReason.audioSessionInterrupt`](audiosessioninterrupt.md) — The system interrupted the audio session.
- [`CHHapticEngine.StoppedReason.applicationSuspended`](applicationsuspended.md) — The system suspended your app.
- [`CHHapticEngine.StoppedReason.gameControllerDisconnect`](gamecontrollerdisconnect.md) — The engine stopped because the associated game controller disconnected from the device.
- [`CHHapticEngine.StoppedReason.idleTimeout`](idletimeout.md) — The engine shut down because you’ve enabled automatic shutdown, and the engine reached its idle timeout.
- [`CHHapticEngine.StoppedReason.notifyWhenFinished`](notifywhenfinished.md) — You’ve asked the system to notify you when it shuts down the engine.
- [`CHHapticEngine.StoppedReason.systemError`](systemerror.md) — A system error stopped the engine.
