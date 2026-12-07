---
title: "layout"
path: /documentation/avfaudio/avaudiochannellayout/layout
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/layout
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# layout

*Instance Property*

The underlying audio channel layout.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var layout: UnsafePointer<AudioChannelLayout> { get }
```

## See Also

### Related Documentation

- [`init(layout:)`](init(layout_)~6bfc1d.md) — Creates an audio channel layout object from an existing one.

### Getting audio channel layout properties

- [`AVAudioChannelCount`](../avaudiochannelcount.md) — The number of audio channels.
- [`channelCount`](channelcount.md) — The number of channels of audio data.
- [`layoutTag`](layouttag.md) — The audio channel’s underlying layout tag.
- [`isEqual(_:)`](isequal(__)~bb77a6.md) — Indicates whether another audio channel layout is exactly equal to the current layout.
