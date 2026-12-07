---
title: "mNumberChannelDescriptions"
path: /documentation/coreaudiotypes/audiochannellayout/mnumberchanneldescriptions
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannellayout/mnumberchanneldescriptions
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mNumberChannelDescriptions

*Instance Property*

The number of items in the `mChannelDescriptions` array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mNumberChannelDescriptions: UInt32
```

## See Also

### Accessing the Data

- [`mChannelBitmap`](mchannelbitmap.md) — If `mChannelLayoutTag` is set to `kAudioChannelLayoutTag_UseChannelBitmap`, this field is the channel-use bitmap.
- [`AudioChannelBitmap`](../audiochannelbitmap.md) — The supported channel bitmaps to use when defining channel layouts.
- [`mChannelDescriptions`](mchanneldescriptions.md) — A variable length array of `mNumberChannelDescription` elements that describes a layout. If the `mChannelLayoutTag` field is set to `kAudioChannelLayoutTag_UseChannelDescriptions`, use this field to describe the layout.
- [`mChannelLayoutTag`](mchannellayouttag.md) — The `AudioChannelLayoutTag` value that indicates the layout. See [Audio Channel Layout Tags](../audio-channel-layout-tags.md) for possible values.
- [`AudioChannelLayoutTag`](../audiochannellayouttag.md) — Identifies a previously-defined channel layout.
- [Audio Channel Layout Tags](../audio-channel-layout-tags.md) — The identifiers that represent audio channel layouts.
- [`AudioChannelLayoutTag_GetNumberOfChannels(_:)`](../audiochannellayouttag_getnumberofchannels(__)~41cff9.md) — Retrieves the number of channels from an audio channel layout tag.
