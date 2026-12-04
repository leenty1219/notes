---
title: "CHHapticEngine.StoppedReason.idleTimeout"
path: /documentation/corehaptics/chhapticengine/stoppedreason/idletimeout
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedreason/idletimeout
kind: case
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.StoppedReason.idleTimeout

*Case*

The engine shut down because you’ve enabled automatic shutdown, and the engine reached its idle timeout.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
case idleTimeout
```

## Discussion

If there’s a time-critical pattern to play, restart the engine. Otherwise, do nothing and the engine will automatically restart when the next pattern plays.

> **Note**
>
>  Delegating engine restart to the system can add a slight delay to the start of the pattern.

## See Also

### Stopped Reasons

- [`CHHapticEngine.StoppedReason.audioSessionInterrupt`](audiosessioninterrupt.md) — The system interrupted the audio session.
- [`CHHapticEngine.StoppedReason.applicationSuspended`](applicationsuspended.md) — The system suspended your app.
- [`CHHapticEngine.StoppedReason.engineDestroyed`](enginedestroyed.md) — The system destroyed the engine.
- [`CHHapticEngine.StoppedReason.gameControllerDisconnect`](gamecontrollerdisconnect.md) — The engine stopped because the associated game controller disconnected from the device.
- [`CHHapticEngine.StoppedReason.notifyWhenFinished`](notifywhenfinished.md) — You’ve asked the system to notify you when it shuts down the engine.
- [`CHHapticEngine.StoppedReason.systemError`](systemerror.md) — A system error stopped the engine.
