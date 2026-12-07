---
title: "AVMutableMetadataItem"
path: /documentation/avfoundation/avmutablemetadataitem
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVMutableMetadataItem

*Class*

A mutable metadata item for an audiovisual asset or for one of its tracks.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVMutableMetadataItem
```

## Overview

You can initialize a mutable metadata item from an existing [`AVMetadataItem`](avmetadataitem.md) object or with a one or more of the basic properties of a metadata item: a key, a key space, a locale, and a value.

## Topics

### Identifying metadata items

- [`identifier`](avmutablemetadataitem/identifier.md) — Indicates the identifier of the metadata item.

### Accessing keys and key spaces

- [`key`](avmutablemetadataitem/key.md) — The key for a mutable metadata item.
- [`keySpace`](avmutablemetadataitem/keyspace.md) — The key space of the metadata item’s key.

### Accessing values

- [`value`](avmutablemetadataitem/value.md) — The value for the mutable metadata item.
- [`extraAttributes`](avmutablemetadataitem/extraattributes.md) — A dictionary of additional attributes for a metadata item.
- [`dataType`](avmutablemetadataitem/datatype.md) — The data type of the metadata item’s value.
- [`stringValue`](avmutablemetadataitem/stringvalue.md) — The value of the metadata item as a string.
- [`numberValue`](avmutablemetadataitem/numbervalue.md) — The value of the metadata item as a number.
- [`dateValue`](avmutablemetadataitem/datevalue.md) — The value of the metadata item as a date.
- [`dataValue`](avmutablemetadataitem/datavalue.md) — The value of the metadata item as a data value.

### Accessing timing

- [`time`](avmutablemetadataitem/time.md) — The timestamp for a mutable metadata item.
- [`startDate`](avmutablemetadataitem/startdate.md) — The start date of the timed metadata.
- [`duration`](avmutablemetadataitem/duration.md) — The duration of a mutable metadata item.

### Accessing language support

- [`locale`](avmutablemetadataitem/locale.md) — The locale for a mutable metadata item.
- [`extendedLanguageTag`](avmutablemetadataitem/extendedlanguagetag.md) — The IETF BCP 47 (RFC 4646) language identifier of the metadata item.

## Relationships

### Inherits From

- [`AVMetadataItem`](avmetadataitem.md) — A metadata item for an audiovisual asset or one of its tracks.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Metadata

- [Retrieving media metadata](retrieving-media-metadata.md) — Load descriptive metadata for media assets and their tracks.
- [`AVMetadataItem`](avmetadataitem.md) — A metadata item for an audiovisual asset or one of its tracks.
- [`AVMetadataIdentifier`](avmetadataidentifier.md) — A structure that defines identifiers for metadata formats.
- [`AVMetadataKey`](avmetadatakey.md) — A structure that defines a metadata key.
- [`AVMetadataKeySpace`](avmetadatakeyspace.md) — A structure that defines a metadata key space.
- [`AVMetadataExtraAttributeKey`](avmetadataextraattributekey.md) — A structure that defines keys for extra metadata attributes.
- [`AVMetadataFormat`](avmetadataformat.md) — A structure that defines metadata formats.
- [`AVMetadataItemFilter`](avmetadataitemfilter.md) — An object that filters selected information from a metadata item.
