---
title: "CHHapticEngine.StoppedReason.systemError"
path: /documentation/corehaptics/chhapticengine/stoppedreason/systemerror
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/stoppedreason/systemerror
kind: case
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEngine.StoppedReason.systemError

*Case*

A system error stopped the engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS, tvOS 14.0+, visionOS 1.0+

```swift
case systemError
```

## Mentioned in

- [Preparing your app to play haptics](../../preparing-your-app-to-play-haptics.md)

## Discussion

Your app should attempt to restart the engine. If the restart attempt fails multiple times, treat the condition as fatal.

## See Also

### Stopped Reasons

- [`CHHapticEngine.StoppedReason.audioSessionInterrupt`](audiosessioninterrupt.md) — The system interrupted the audio session.
- [`CHHapticEngine.StoppedReason.applicationSuspended`](applicationsuspended.md) — The system suspended your app.
- [`CHHapticEngine.StoppedReason.engineDestroyed`](enginedestroyed.md) — The system destroyed the engine.
- [`CHHapticEngine.StoppedReason.gameControllerDisconnect`](gamecontrollerdisconnect.md) — The engine stopped because the associated game controller disconnected from the device.
- [`CHHapticEngine.StoppedReason.idleTimeout`](idletimeout.md) — The engine shut down because you’ve enabled automatic shutdown, and the engine reached its idle timeout.
- [`CHHapticEngine.StoppedReason.notifyWhenFinished`](notifywhenfinished.md) — You’ve asked the system to notify you when it shuts down the engine.
