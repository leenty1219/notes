---
title: "AudioChannelLayoutTag_GetNumberOfChannels(_:)"
path: /documentation/coreaudiotypes/audiochannellayouttag_getnumberofchannels(_:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannellayouttag_getnumberofchannels(_:)
kind: func
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelLayoutTag_GetNumberOfChannels(_:)

*Function*

Retrieves the number of channels from an audio channel layout tag.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func AudioChannelLayoutTag_GetNumberOfChannels(_ inLayoutTag: AudioChannelLayoutTag) -> UInt32
```

## Parameters

- `inLayoutTag`: The layout tag from which to retrieve the number of channels.

## Return Value

A count of audio channels.

## See Also

### Accessing the Data

- [`mChannelBitmap`](audiochannellayout/mchannelbitmap.md) — If `mChannelLayoutTag` is set to `kAudioChannelLayoutTag_UseChannelBitmap`, this field is the channel-use bitmap.
- [`AudioChannelBitmap`](audiochannelbitmap.md) — The supported channel bitmaps to use when defining channel layouts.
- [`mChannelDescriptions`](audiochannellayout/mchanneldescriptions.md) — A variable length array of `mNumberChannelDescription` elements that describes a layout. If the `mChannelLayoutTag` field is set to `kAudioChannelLayoutTag_UseChannelDescriptions`, use this field to describe the layout.
- [`mChannelLayoutTag`](audiochannellayout/mchannellayouttag.md) — The `AudioChannelLayoutTag` value that indicates the layout. See [Audio Channel Layout Tags](audio-channel-layout-tags.md) for possible values.
- [`AudioChannelLayoutTag`](audiochannellayouttag.md) — Identifies a previously-defined channel layout.
- [Audio Channel Layout Tags](audio-channel-layout-tags.md) — The identifiers that represent audio channel layouts.
- [`mNumberChannelDescriptions`](audiochannellayout/mnumberchanneldescriptions.md) — The number of items in the `mChannelDescriptions` array.
