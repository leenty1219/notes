---
title: "isStandard"
path: /documentation/avfaudio/avaudioformat/isstandard
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/isstandard
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isStandard

*Instance Property*

A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isStandard: Bool { get }
```

## Discussion

This value returns [`true`](../../swift/true.md) if the format is [`AVAudioCommonFormat.pcmFormatFloat32`](../avaudiocommonformat/pcmformatfloat32.md); otherwise, [`false`](../../swift/false.md).

## See Also

### Determining the audio format

- [`isInterleaved`](isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`commonFormat`](commonformat.md) — The common format identifier instance.
- [`AVAudioCommonFormat`](../avaudiocommonformat.md) — The format options that describe common audio formats.
- [`settings`](settings.md) — A dictionary that represents the format as a dictionary using audio setting keys.
- [`magicCookie`](magiccookie.md) — An object that contains metadata that encoders and decoders require.
