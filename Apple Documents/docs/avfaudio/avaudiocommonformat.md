---
title: "AVAudioCommonFormat"
path: /documentation/avfaudio/avaudiocommonformat
url: https://developer.apple.com/documentation/avfaudio/avaudiocommonformat
kind: enum
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioCommonFormat

*Enumeration*

The format options that describe common audio formats.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
enum AVAudioCommonFormat
```

## Topics

### Creating a common format

- [`init(rawValue:)`](avaudiocommonformat/init(rawvalue_)~856649.md)

### Choosing a sample format

- [`AVAudioCommonFormat.otherFormat`](avaudiocommonformat/otherformat.md) — A format other than one the enumeration specifies.
- [`AVAudioCommonFormat.pcmFormatFloat32`](avaudiocommonformat/pcmformatfloat32.md) — A format that represents the standard format as native-endian floats.
- [`AVAudioCommonFormat.pcmFormatFloat64`](avaudiocommonformat/pcmformatfloat64.md) — A format that represents native-endian doubles.
- [`AVAudioCommonFormat.pcmFormatInt16`](avaudiocommonformat/pcmformatint16.md) — A format that represents signed 16-bit native-endian integers.
- [`AVAudioCommonFormat.pcmFormatInt32`](avaudiocommonformat/pcmformatint32.md) — A format that represents signed 32-bit native-endian integers.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the audio format

- [`isInterleaved`](avaudioformat/isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`isStandard`](avaudioformat/isstandard.md) — A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.
- [`commonFormat`](avaudioformat/commonformat.md) — The common format identifier instance.
- [`settings`](avaudioformat/settings.md) — A dictionary that represents the format as a dictionary using audio setting keys.
- [`magicCookie`](avaudioformat/magiccookie.md) — An object that contains metadata that encoders and decoders require.
