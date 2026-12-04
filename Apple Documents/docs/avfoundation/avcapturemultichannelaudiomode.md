---
title: "AVCaptureMultichannelAudioMode"
path: /documentation/avfoundation/avcapturemultichannelaudiomode
url: https://developer.apple.com/documentation/avfoundation/avcapturemultichannelaudiomode
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureMultichannelAudioMode

*Enumeration*

Constants that indicate the modes of multichannel audio.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
enum AVCaptureMultichannelAudioMode
```

## Topics

### Modes

- [`AVCaptureMultichannelAudioMode.none`](avcapturemultichannelaudiomode/none.md) — A mode that indicates there’s no multichannel audio.
- [`AVCaptureMultichannelAudioMode.stereo`](avcapturemultichannelaudiomode/stereo.md) — A mode that indicates the recording uses stereo audio.
- [`AVCaptureMultichannelAudioMode.firstOrderAmbisonics`](avcapturemultichannelaudiomode/firstorderambisonics.md) — An audio mode that indicates the recording uses first-order ambisonics.

### Initializers

- [`init(rawValue:)`](avcapturemultichannelaudiomode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring audio properties

- [`isMultichannelAudioModeSupported(_:)`](avcapturedeviceinput/ismultichannelaudiomodesupported(__)~b0fe8f.md) — A Boolean value that indicates whether the input supports the specified multichannel audio mode.
- [`multichannelAudioMode`](avcapturedeviceinput/multichannelaudiomode.md) — The multichannel audio mode to apply when recording audio.
- [`isWindNoiseRemovalSupported`](avcapturedeviceinput/iswindnoiseremovalsupported.md)
- [`isWindNoiseRemovalEnabled`](avcapturedeviceinput/iswindnoiseremovalenabled.md)
