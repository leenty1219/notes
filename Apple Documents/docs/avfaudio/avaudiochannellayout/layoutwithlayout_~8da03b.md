---
title: "layoutWithLayout:"
path: /documentation/avfaudio/avaudiochannellayout/layoutwithlayout:
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout/layoutwithlayout:
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# layoutWithLayout:

*Type Method*

Creates an audio channel layout object from an existing one.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) layoutWithLayout:(const AudioChannelLayout *) layout;
```

## Parameters

- `layout`: The existing audio channel layout object.

## Return Value

A new `AVAudioChannelLayout` object.

## Discussion

If the layout’s tag is [`kAudioChannelLayoutTag_UseChannelDescriptions`](../../coreaudiotypes/kaudiochannellayouttag_usechanneldescriptions.md), the method attempts to convert it to a more specific tag.

## See Also

### Creating an audio channel layout

- [`init(layout:)`](init(layout_)~6bfc1d.md) — Creates an audio channel layout object from an existing one.
- [`init(layoutTag:)`](init(layouttag_)~e80986.md) — Creates an audio channel layout object from a layout tag.
- [`layoutWithLayoutTag:`](layoutwithlayouttag_~7526ec.md) — Creates an audio channel layout object from an audio channel layout tag.
