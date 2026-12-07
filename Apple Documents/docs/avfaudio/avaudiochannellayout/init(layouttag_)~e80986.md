---
title: "init(layoutTag:)"
path: /documentation/avfaudio/avaudiochannellayout/init(layouttag:)
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/init(layouttag:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(layoutTag:)

*Initializer*

Creates an audio channel layout object from a layout tag.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(layoutTag: AudioChannelLayoutTag)
```

## Parameters

- `layoutTag`: The audio channel layout tag.

## Return Value

A new `AVAudioChannelLayout` object, or `nil` if `layoutTag` is [`kAudioChannelLayoutTag_UseChannelDescriptions`](../../coreaudiotypes/kaudiochannellayouttag_usechanneldescriptions.md) or [`kAudioChannelLayoutTag_UseChannelBitmap`](../../coreaudiotypes/kaudiochannellayouttag_usechannelbitmap.md).

## See Also

### Creating an audio channel layout

- [`init(layout:)`](init(layout_)~6bfc1d.md) — Creates an audio channel layout object from an existing one.
