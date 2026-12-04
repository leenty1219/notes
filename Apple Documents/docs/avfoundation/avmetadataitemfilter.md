---
title: "AVMetadataItemFilter"
path: /documentation/avfoundation/avmetadataitemfilter
url: https://developer.apple.com/documentation/avfoundation/avmetadataitemfilter
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMetadataItemFilter

*Class*

An object that filters selected information from a metadata item.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMetadataItemFilter
```

## Overview

Filter instances are opaque, unmodifiable objects, that you create with the [`forSharing()`](avmetadataitemfilter/forsharing().md) class method.

## Topics

### Creating a metadata item filter

- [`forSharing()`](avmetadataitemfilter/forsharing().md) — Returns a metadata filter to use for sharing assets.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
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
- [`AVMetadataFormat`](avmetadataformat.md) — A structure that defines metadata formats.
