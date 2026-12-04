---
title: "AVAudioSession.InterruptionReason"
path: /documentation/avfaudio/avaudiosession/interruptionreason
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/interruptionreason
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.InterruptionReason

*Enumeration*

Constants that define the reasons for an audio session interruption.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum InterruptionReason
```

## Topics

### Creating an interruption reason

- [`init(rawValue:)`](interruptionreason/init(rawvalue_)~856649.md)

### Identifying interruption reasons

- [`AVAudioSession.InterruptionReason.default`](interruptionreason/default.md) — The system interrupts this audio session when it activates another.
- [`AVAudioSession.InterruptionReason.builtInMicMuted`](interruptionreason/builtinmicmuted.md) — The system interrupts the audio session when the device mutes the built-in microphone.
- [`AVAudioSession.InterruptionReason.routeDisconnected`](interruptionreason/routedisconnected.md) — The system interrupts the audio session due to a disconnection of an audio route.
- [`AVAudioSession.InterruptionReason.sceneWasBackgrounded`](interruptionreason/scenewasbackgrounded.md) — The system backgrounds the scene and interrupts the audio session.
- [`AVAudioSession.InterruptionReason.appWasSuspended`](interruptionreason/appwassuspended.md) — The system suspends the app and interrupts the audio session. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### User info values

- [`AVAudioSession.InterruptionType`](interruptiontype.md) — Constants that describe the type of an audio interruption. *(deprecated)*
- [`AVAudioSession.InterruptionOptions`](interruptionoptions.md) — Constants that indicate the state of an audio session after an interruption. *(deprecated)*
