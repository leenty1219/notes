---
title: "AVMetadataExtraAttributeKey"
path: /documentation/avfoundation/avmetadataextraattributekey
url: https://developer.apple.com/documentation/avfoundation/avmetadataextraattributekey
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVMetadataExtraAttributeKey

*Structure*

A structure that defines keys for extra metadata attributes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVMetadataExtraAttributeKey
```

## Topics

### Extra attribute keys

- [`valueURI`](avmetadataextraattributekey/valueuri.md) — A key that identifies a resource to use as the item’s value.
- [`baseURI`](avmetadataextraattributekey/baseuri.md) — A key that identifies the base URI the item uses to resolve its related URIs.
- [`info`](avmetadataextraattributekey/info.md) — A key that identifies more information about the item.

### Initializers

- [`init(_:)`](avmetadataextraattributekey/init(__)~00a2b9.md) — Creates an extra attribute key with a string.
- [`init(rawValue:)`](avmetadataextraattributekey/init(rawvalue_)~856649.md) — Creates an extra attribute key with a raw string value.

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
- [`AVMetadataFormat`](avmetadataformat.md) — A structure that defines metadata formats.
- [`AVMetadataItemFilter`](avmetadataitemfilter.md) — An object that filters selected information from a metadata item.
