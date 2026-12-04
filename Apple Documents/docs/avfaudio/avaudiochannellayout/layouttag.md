---
title: "layoutTag"
path: /documentation/avfaudio/avaudiochannellayout/layouttag
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/layouttag
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# layoutTag

*Instance Property*

The audio channel’s underlying layout tag.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var layoutTag: AudioChannelLayoutTag { get }
```

## See Also

### Related Documentation

- [`init(layoutTag:)`](init(layouttag_)~e80986.md) — Creates an audio channel layout object from a layout tag.

### Getting audio channel layout properties

- [`AVAudioChannelCount`](../avaudiochannelcount.md) — The number of audio channels.
- [`channelCount`](channelcount.md) — The number of channels of audio data.
- [`layout`](layout.md) — The underlying audio channel layout.
- [`isEqual(_:)`](isequal(__)~bb77a6.md) — Indicates whether another audio channel layout is exactly equal to the current layout.
