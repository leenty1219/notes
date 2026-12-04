---
title: "AudioChannelLayout"
path: /documentation/coreaudiotypes/audiochannellayout
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannellayout
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelLayout

*Structure*

A structure that specifies a channel layout in a file or in hardware.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioChannelLayout
```

## Topics

### Accessing the Data

- [`mChannelBitmap`](audiochannellayout/mchannelbitmap.md) — If `mChannelLayoutTag` is set to `kAudioChannelLayoutTag_UseChannelBitmap`, this field is the channel-use bitmap.
- [`AudioChannelBitmap`](audiochannelbitmap.md) — The supported channel bitmaps to use when defining channel layouts.
- [`mChannelDescriptions`](audiochannellayout/mchanneldescriptions.md) — A variable length array of `mNumberChannelDescription` elements that describes a layout. If the `mChannelLayoutTag` field is set to `kAudioChannelLayoutTag_UseChannelDescriptions`, use this field to describe the layout.
- [`mChannelLayoutTag`](audiochannellayout/mchannellayouttag.md) — The `AudioChannelLayoutTag` value that indicates the layout. See [Audio Channel Layout Tags](audio-channel-layout-tags.md) for possible values.
- [`AudioChannelLayoutTag`](audiochannellayouttag.md) — Identifies a previously-defined channel layout.
- [Audio Channel Layout Tags](audio-channel-layout-tags.md) — The identifiers that represent audio channel layouts.
- [`mNumberChannelDescriptions`](audiochannellayout/mnumberchanneldescriptions.md) — The number of items in the `mChannelDescriptions` array.
- [`AudioChannelLayoutTag_GetNumberOfChannels(_:)`](audiochannellayouttag_getnumberofchannels(__)~41cff9.md) — Retrieves the number of channels from an audio channel layout tag.

### Initializers

- [`init()`](audiochannellayout/init().md)
- [`init(mChannelLayoutTag:mChannelBitmap:mNumberChannelDescriptions:mChannelDescriptions:)`](audiochannellayout/init(mchannellayouttag_mchannelbitmap_mnumberchanneldescriptions_mchanneldescriptions_)~9b4c27.md)

### Structures

- [`AudioChannelLayout.UnsafeMutablePointer`](audiochannellayout/unsafemutablepointer.md)
- [`AudioChannelLayout.UnsafePointer`](audiochannellayout/unsafepointer.md)

### Type Methods

- [`allocate(maximumDescriptions:)`](audiochannellayout/allocate(maximumdescriptions_)~235e08.md)
- [`sizeInBytes(maximumDescriptions:)`](audiochannellayout/sizeinbytes(maximumdescriptions_)~c3368b.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Channels

- [`AudioChannelDescription`](audiochanneldescription.md) — A structure that describes a channel of audio data.
