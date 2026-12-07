---
title: "AVCaptureDevice.MicrophoneMode"
path: /documentation/avfoundation/avcapturedevice/microphonemode
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/microphonemode
kind: enum
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# AVCaptureDevice.MicrophoneMode

*Enumeration*

Constants that define the available microphone modes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
enum MicrophoneMode
```

## Topics

### Microphone modes

- [`AVCaptureDevice.MicrophoneMode.standard`](microphonemode/standard.md) — A mode that processes microphone audio with standard voice DSP.
- [`AVCaptureDevice.MicrophoneMode.wideSpectrum`](microphonemode/widespectrum.md) — A mode that minimizes microphone audio processing to capture all sounds in the room.
- [`AVCaptureDevice.MicrophoneMode.voiceIsolation`](microphonemode/voiceisolation.md) — A mode that processes microphone audio to isolate the voice and attenuate other signals.

### Initializers

- [`init(rawValue:)`](microphonemode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the microphone mode

- [`activeMicrophoneMode`](activemicrophonemode.md) — The device’s active microphone mode.
- [`preferredMicrophoneMode`](preferredmicrophonemode.md) — The microphone mode that the user selects in Control Center.
