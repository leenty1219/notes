---
title: "AVMetadataFormat"
path: /documentation/avfoundation/avmetadataformat
url: https://developer.apple.com/documentation/avfoundation/avmetadataformat
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMetadataFormat

*Structure*

A structure that defines metadata formats.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVMetadataFormat
```

## Mentioned in

- [Retrieving media metadata](retrieving-media-metadata.md)

## Topics

### Metadata formats

- [`hlsMetadata`](avmetadataformat/hlsmetadata.md) — The HLS metadata format.
- [`iTunesMetadata`](avmetadataformat/itunesmetadata.md) — The iTunes metadata format.
- [`id3Metadata`](avmetadataformat/id3metadata.md) — The ID3 metadata format.
- [`isoUserData`](avmetadataformat/isouserdata.md) — The ISO user data metadata format.
- [`quickTimeMetadata`](avmetadataformat/quicktimemetadata.md) — The QuickTime metadata format.
- [`quickTimeUserData`](avmetadataformat/quicktimeuserdata.md) — The QuickTime user data metadata format.
- [`unknown`](avmetadataformat/unknown.md) — An unknown metadata format.

### Initializers

- [`init(rawValue:)`](avmetadataformat/init(rawvalue_)~856649.md) — Creates a metadata format with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metadata

- [Retrieving media metadata](retrieving-media-metadata.md) — Load descriptive metadata for media assets and their tracks.
- [`AVMetadataItem`](avmetadataitem.md) — A metadata item for an audiovisual asset or one of its tracks.
- [`AVMutableMetadataItem`](avmutablemetadataitem.md) — A mutable metadata item for an audiovisual asset or for one of its tracks.
- [`AVMetadataIdentifier`](avmetadataidentifier.md) — A structure that defines identifiers for metadata formats.
- [`AVMetadataKey`](avmetadatakey.md) — A structure that defines a metadata key.
- [`AVMetadataKeySpace`](avmetadatakeyspace.md) — A structure that defines a metadata key space.
- [`AVMetadataExtraAttributeKey`](avmetadataextraattributekey.md) — A structure that defines keys for extra metadata attributes.
- [`AVMetadataItemFilter`](avmetadataitemfilter.md) — An object that filters selected information from a metadata item.
