---
title: "settings"
path: /documentation/avfaudio/avaudioformat/settings
url: https://developer.apple.com/documentation/avfaudio/avaudioformat/settings
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# settings

*Instance Property*

A dictionary that represents the format as a dictionary using audio setting keys.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var settings: [String : Any] { get }
```

## Discussion

The settings dictionary doesn’t support all formats that [`AudioStreamBasicDescription`](../../coreaudiotypes/audiostreambasicdescription.md) represents (the underlying implementation), in which case, this property returns `nil`.

## See Also

### Determining the audio format

- [`isInterleaved`](isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`isStandard`](isstandard.md) — A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.
- [`commonFormat`](commonformat.md) — The common format identifier instance.
- [`AVAudioCommonFormat`](../avaudiocommonformat.md) — The format options that describe common audio formats.
- [`magicCookie`](magiccookie.md) — An object that contains metadata that encoders and decoders require.
