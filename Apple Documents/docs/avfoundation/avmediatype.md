---
title: "AVMediaType"
path: /documentation/avfoundation/avmediatype
url: https://developer.apple.com/documentation/avfoundation/avmediatype
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMediaType

*Structure*

An identifier for various media types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVMediaType
```

## Topics

### Media types

- [`audio`](avmediatype/audio.md) — The media contains audio media.
- [`auxiliaryPicture`](avmediatype/auxiliarypicture.md)
- [`closedCaption`](avmediatype/closedcaption.md) — The media contains closed-caption content.
- [`depthData`](avmediatype/depthdata.md) — The media contains depth data.
- [`haptic`](avmediatype/haptic.md) — The media contains haptic content.
- [`metadata`](avmediatype/metadata.md) — The media contains metadata.
- [`metadataObject`](avmediatype/metadataobject.md) — The media contains metadata objects.
- [`muxed`](avmediatype/muxed.md) — The media contains muxed media.
- [`subtitle`](avmediatype/subtitle.md) — The media contains subtitles.
- [`text`](avmediatype/text.md) — The media contains text.
- [`timecode`](avmediatype/timecode.md) — The media contains a time code.
- [`video`](avmediatype/video.md) — The media contains video.

### Initializers

- [`init(_:)`](avmediatype/init(__)~00a2b9.md) — Creates a media type with a string.
- [`init(rawValue:)`](avmediatype/init(rawvalue_)~856649.md) — Creates a media type with a raw string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Media types

- [`AVMediaCharacteristic`](avmediacharacteristic.md) — A structure that defines media data characteristics.
