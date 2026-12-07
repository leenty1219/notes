---
title: "magicCookie"
path: /documentation/avfaudio/avaudioformat/magiccookie
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/magiccookie
kind: property
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# magicCookie

*Instance Property*

An object that contains metadata that encoders and decoders require.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var magicCookie: Data? { get set }
```

## Discussion

Encoders produce a `magicCookie` object, and some decoders require it to decode properly.

## See Also

### Determining the audio format

- [`isInterleaved`](isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`isStandard`](isstandard.md) — A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.
- [`commonFormat`](commonformat.md) — The common format identifier instance.
- [`AVAudioCommonFormat`](../avaudiocommonformat.md) — The format options that describe common audio formats.
- [`settings`](settings.md) — A dictionary that represents the format as a dictionary using audio setting keys.
