---
title: "AVAudioSession.InterruptionReason.appWasSuspended"
path: /documentation/avfaudio/avaudiosession/interruptionreason/appwassuspended
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptionreason/appwassuspended
kind: case
module: AVFAudio
platforms: "iOS 14.5+ (deprecated 16.0), iPadOS 14.5+ (deprecated 16.0), Mac Catalyst 14.5+ (deprecated 16.0), tvOS 14.5+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 7.4+ (deprecated 9.0)"
---

# AVAudioSession.InterruptionReason.appWasSuspended

*Case*

The system suspends the app and interrupts the audio session.

**Availability:** iOS 14.5+ (deprecated 16.0), iPadOS 14.5+ (deprecated 16.0), Mac Catalyst 14.5+ (deprecated 16.0), tvOS 14.5+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 7.4+ (deprecated 9.0)

```swift
case appWasSuspended
```

## Discussion

Starting in iOS 10, the system deactivates the audio session of most apps when it suspends the app process. The next time the app runs, it receives a notification that the system deactivated its audio session. This notification is necessarily delayed in time, because the system can’t send it until the app restarts.

## See Also

### Identifying interruption reasons

- [`AVAudioSession.InterruptionReason.default`](default.md) — The system interrupts this audio session when it activates another.
- [`AVAudioSession.InterruptionReason.builtInMicMuted`](builtinmicmuted.md) — The system interrupts the audio session when the device mutes the built-in microphone.
- [`AVAudioSession.InterruptionReason.routeDisconnected`](routedisconnected.md) — The system interrupts the audio session due to a disconnection of an audio route.
- [`AVAudioSession.InterruptionReason.sceneWasBackgrounded`](scenewasbackgrounded.md) — The system backgrounds the scene and interrupts the audio session.
