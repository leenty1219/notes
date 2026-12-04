---
title: "init(layout:)"
path: /documentation/avfaudio/avaudiochannellayout/init(layout:)
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/init(layout:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(layout:)

*Initializer*

Creates an audio channel layout object from an existing one.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(layout: UnsafePointer<AudioChannelLayout>)
```

## Parameters

- `layout`: The existing audio channel layout object.

## Return Value

A new `AVAudioChannelLayout` object.

## Discussion

If the audio channel layout object’s tag is [`kAudioChannelLayoutTag_UseChannelDescriptions`](../../coreaudiotypes/kaudiochannellayouttag_usechanneldescriptions.md), this initializer attempts to convert it to a more specific tag.

## See Also

### Related Documentation

- [`layout`](layout.md) — The underlying audio channel layout.

### Creating an audio channel layout

- [`init(layoutTag:)`](init(layouttag_)~e80986.md) — Creates an audio channel layout object from a layout tag.
