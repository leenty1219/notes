---
title: "AudioChannelBitmap"
path: /documentation/coreaudiotypes/audiochannelbitmap
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannelbitmap
kind: struct
module: Core Audio Types
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelBitmap

*Structure*

The supported channel bitmaps to use when defining channel layouts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioChannelBitmap
```

## Topics

### Left

- [`bit_Left`](audiochannelbitmap/bit_left.md) — The left channel.
- [`bit_LeftCenter`](audiochannelbitmap/bit_leftcenter.md) — The left center channel.
- [`bit_LeftSurround`](audiochannelbitmap/bit_leftsurround.md) — The left surround channel.
- [`bit_LeftSurroundDirect`](audiochannelbitmap/bit_leftsurrounddirect.md) — The left surround direct channel.
- [`bit_LeftTopFront`](audiochannelbitmap/bit_lefttopfront.md) — The left-top front channel.
- [`bit_LeftTopMiddle`](audiochannelbitmap/bit_lefttopmiddle.md) — The left-top middle channel.
- [`bit_LeftTopRear`](audiochannelbitmap/bit_lefttoprear.md) — The left-top rear channel.
- [`bit_TopBackLeft`](audiochannelbitmap/bit_topbackleft.md) — The top-back left channel.
- [`bit_VerticalHeightLeft`](audiochannelbitmap/bit_verticalheightleft.md) — The vertical height left channel.

### Center

- [`bit_Center`](audiochannelbitmap/bit_center.md) — The center channel.
- [`bit_CenterSurround`](audiochannelbitmap/bit_centersurround.md) — The center surround channel.
- [`bit_CenterTopFront`](audiochannelbitmap/bit_centertopfront.md) — The top-front center channel.
- [`bit_CenterTopMiddle`](audiochannelbitmap/bit_centertopmiddle.md) — The top-middle center channel.
- [`bit_CenterTopRear`](audiochannelbitmap/bit_centertoprear.md) — The top-right center channel.
- [`bit_TopBackCenter`](audiochannelbitmap/bit_topbackcenter.md) — The top-back center channel.
- [`bit_TopCenterSurround`](audiochannelbitmap/bit_topcentersurround.md) — The top center surround channel.
- [`bit_VerticalHeightCenter`](audiochannelbitmap/bit_verticalheightcenter.md) — The vertical height center channel.

### Right

- [`bit_Right`](audiochannelbitmap/bit_right.md) — The right channel.
- [`bit_RightCenter`](audiochannelbitmap/bit_rightcenter.md) — The right center channel.
- [`bit_RightSurround`](audiochannelbitmap/bit_rightsurround.md) — The rIght surround channel.
- [`bit_RightSurroundDirect`](audiochannelbitmap/bit_rightsurrounddirect.md) — The right surround direct channel.
- [`bit_RightTopFront`](audiochannelbitmap/bit_righttopfront.md) — The top-front front channel.
- [`bit_RightTopMiddle`](audiochannelbitmap/bit_righttopmiddle.md) — The top-middle right channel.
- [`bit_RightTopRear`](audiochannelbitmap/bit_righttoprear.md) — The top-rear right channel.
- [`bit_TopBackRight`](audiochannelbitmap/bit_topbackright.md) — The top-back right channel.
- [`bit_VerticalHeightRight`](audiochannelbitmap/bit_verticalheightright.md) — The vertical height right channel.

### Low-Frequency Effects

- [`bit_LFEScreen`](audiochannelbitmap/bit_lfescreen.md) — The Low Frequency Effects (LFE) screen channel.

### Initializers

- [`init(rawValue:)`](audiochannelbitmap/init(rawvalue_)~856649.md) — Creates an audio channel bitmap.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing the Data

- [`mChannelBitmap`](audiochannellayout/mchannelbitmap.md) — If `mChannelLayoutTag` is set to `kAudioChannelLayoutTag_UseChannelBitmap`, this field is the channel-use bitmap.
- [`mChannelDescriptions`](audiochannellayout/mchanneldescriptions.md) — A variable length array of `mNumberChannelDescription` elements that describes a layout. If the `mChannelLayoutTag` field is set to `kAudioChannelLayoutTag_UseChannelDescriptions`, use this field to describe the layout.
- [`mChannelLayoutTag`](audiochannellayout/mchannellayouttag.md) — The `AudioChannelLayoutTag` value that indicates the layout. See [Audio Channel Layout Tags](audio-channel-layout-tags.md) for possible values.
- [`AudioChannelLayoutTag`](audiochannellayouttag.md) — Identifies a previously-defined channel layout.
- [Audio Channel Layout Tags](audio-channel-layout-tags.md) — The identifiers that represent audio channel layouts.
- [`mNumberChannelDescriptions`](audiochannellayout/mnumberchanneldescriptions.md) — The number of items in the `mChannelDescriptions` array.
- [`AudioChannelLayoutTag_GetNumberOfChannels(_:)`](audiochannellayouttag_getnumberofchannels(__)~41cff9.md) — Retrieves the number of channels from an audio channel layout tag.
