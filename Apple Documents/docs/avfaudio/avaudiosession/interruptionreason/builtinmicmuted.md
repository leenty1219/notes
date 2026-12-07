---
title: "AVAudioSession.InterruptionReason.builtInMicMuted"
path: /documentation/avfaudio/avaudiosession/interruptionreason/builtinmicmuted
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptionreason/builtinmicmuted
kind: case
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.InterruptionReason.builtInMicMuted

*Case*

The system interrupts the audio session when the device mutes the built-in microphone.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
case builtInMicMuted
```

## Discussion

This interruption reason typically occurs when a user closes an iPad’s Smart Folio cover.

## See Also

### Identifying interruption reasons

- [`AVAudioSession.InterruptionReason.default`](default.md) — The system interrupts this audio session when it activates another.
- [`AVAudioSession.InterruptionReason.routeDisconnected`](routedisconnected.md) — The system interrupts the audio session due to a disconnection of an audio route.
- [`AVAudioSession.InterruptionReason.sceneWasBackgrounded`](scenewasbackgrounded.md) — The system backgrounds the scene and interrupts the audio session.
- [`AVAudioSession.InterruptionReason.appWasSuspended`](appwassuspended.md) — The system suspends the app and interrupts the audio session. *(deprecated)*
