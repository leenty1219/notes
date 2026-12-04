---
title: "audioStreamBasicDescription"
path: /documentation/coremedia/cmformatdescription/audiostreambasicdescription
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/audiostreambasicdescription
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# audioStreamBasicDescription

*Instance Property*

The audio stream description.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var audioStreamBasicDescription: AudioStreamBasicDescription? { get }
```

## See Also

### Inspecting Format Descriptions

- [`audioFormatList`](audioformatlist.md) — The audio format list items that describe the audio formats.
- [`audioChannelLayout`](audiochannellayout.md) — The audio channel layout.
- [`dimensions`](dimensions.md) — The encoded pixels not including the pixel aspect ratio or clean aperture tags.
- [`extensions`](extensions-swift.property.md) — A dictionary that contains all of the extensions.
- [`frameDuration`](frameduration.md) — The duration of each frame.
- [`frameQuanta`](framequanta.md) — The frames per second for the time code, or the frame per tick for counter mode.
- [`identifiers`](identifiers.md) — An array of metadata identifiers.
- [`magicCookie`](magiccookie.md) — A copy of the magic cookie, if any.
- [`mediaSubType`](mediasubtype-swift.property.md) — The media subtype.
- [`mediaType`](mediatype-swift.property.md) — The media type.
- [`mostCompatibleFormat`](mostcompatibleformat.md) — The most compatible audio format list item.
- [`nalUnitHeaderLength`](nalunitheaderlength.md) — The size, in bytes, of the unit length field in an AVC or HEVC video sample or parameter set sample.
- [`parameterSets`](parametersets.md) — The parameter sets that an H.264 or HEVC format contains.
- [`richestDecodableFormat`](richestdecodableformat.md) — The audio format list item the system validates.
- [`timeCodeFlags`](timecodeflags.md) — The flags for the available time codes.
