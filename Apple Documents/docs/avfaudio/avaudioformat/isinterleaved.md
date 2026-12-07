---
title: "isInterleaved"
path: /documentation/avfaudio/avaudioformat/isinterleaved
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/isinterleaved
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isInterleaved

*Instance Property*

A Boolean value that indicates whether the samples mix into one stream.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isInterleaved: Bool { get }
```

## Discussion

This value is only valid for PCM formats.

## See Also

### Determining the audio format

- [`isStandard`](isstandard.md) — A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.
- [`commonFormat`](commonformat.md) — The common format identifier instance.
- [`AVAudioCommonFormat`](../avaudiocommonformat.md) — The format options that describe common audio formats.
- [`settings`](settings.md) — A dictionary that represents the format as a dictionary using audio setting keys.
- [`magicCookie`](magiccookie.md) — An object that contains metadata that encoders and decoders require.
