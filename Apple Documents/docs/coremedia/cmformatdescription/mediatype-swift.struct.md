---
title: "CMFormatDescription.MediaType"
path: /documentation/coremedia/cmformatdescription/mediatype-swift.struct
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/mediatype-swift.struct
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMFormatDescription.MediaType

*Structure*

A type that describes format description media.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct MediaType
```

## Topics

### Media Types

- [`audio`](mediatype-swift.struct/audio.md)
- [`closedCaption`](mediatype-swift.struct/closedcaption.md)
- [`metadata`](mediatype-swift.struct/metadata.md)
- [`muxed`](mediatype-swift.struct/muxed.md)
- [`subtitle`](mediatype-swift.struct/subtitle.md)
- [`text`](mediatype-swift.struct/text.md)
- [`timeCode`](mediatype-swift.struct/timecode.md)
- [`video`](mediatype-swift.struct/video.md)
- [`taggedBufferGroup`](mediatype-swift.struct/taggedbuffergroup.md)

## Relationships

### Conforms To

- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`extensionKeysCommonWithImageBuffers`](extensionkeyscommonwithimagebuffers.md) — A constant that represents keys you use with video format description extensions and image buffers.
- [`typeID`](typeid.md) — A type identifier that corresponds to a description object.
- [`CMFormatDescription.MediaSubType`](mediasubtype-swift.struct.md) — A type that describes format description media subtypes.
- [`CMFormatDescription.TimeCode`](timecode.md) — A type that describes format description time codes.
- [`CMFormatDescription.EqualityMask`](equalitymask.md) — A type that describes format description equality masks.
- [`CMFormatDescription.Extensions`](extensions-swift.struct.md) — A type that describes format description extensions.
- [`CMFormatDescription.ParameterSetCollection`](parametersetcollection.md) — Collection of parameter sets in a video format description.
