---
title: "AVMetadataKeySpace"
path: /documentation/avfoundation/avmetadatakeyspace
url: https://developer.apple.com/documentation/avfoundation/avmetadatakeyspace
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMetadataKeySpace

*Structure*

A structure that defines a metadata key space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVMetadataKeySpace
```

## Topics

### Common key space

- [`common`](avmetadatakeyspace/common.md) — The common key space.

### Format-specific key spaces

- [`audioFile`](avmetadatakeyspace/audiofile.md) — The AudioToolbox audio file key space.
- [`hlsDateRange`](avmetadatakeyspace/hlsdaterange.md) — The HTTP Live Streaming key space.
- [`iTunes`](avmetadatakeyspace/itunes.md) — The iTunes key space.
- [`icy`](avmetadatakeyspace/icy.md) — The Icecast/ShoutCAST streaming key space.
- [`id3`](avmetadatakeyspace/id3.md) — The ID3 key space.
- [`isoUserData`](avmetadatakeyspace/isouserdata.md) — The ISO key space.
- [`quickTimeMetadata`](avmetadatakeyspace/quicktimemetadata.md) — The QuickTime metadata key space.
- [`quickTimeUserData`](avmetadatakeyspace/quicktimeuserdata.md) — The QuickTime user data key space.

### Initializers

- [`init(_:)`](avmetadatakeyspace/init(__)~00a2b9.md) — Creates a key space with a string.
- [`init(rawValue:)`](avmetadatakeyspace/init(rawvalue_)~856649.md) — Creates a key space with a raw string value.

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
- [`AVMetadataExtraAttributeKey`](avmetadataextraattributekey.md) — A structure that defines keys for extra metadata attributes.
- [`AVMetadataFormat`](avmetadataformat.md) — A structure that defines metadata formats.
- [`AVMetadataItemFilter`](avmetadataitemfilter.md) — An object that filters selected information from a metadata item.
