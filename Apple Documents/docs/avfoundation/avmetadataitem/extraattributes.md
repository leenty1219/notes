---
title: "extraAttributes"
path: /documentation/avfoundation/avmetadataitem/extraattributes
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/extraattributes
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# extraAttributes

*Instance Property*

A dictionary of additional attributes for a metadata item.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var extraAttributes: [AVMetadataExtraAttributeKey : Any]? { get }
```

## Discussion

Extra attributes, when they’re present, are specific to metadata container formats and keys in their associated key-spaces. For example, a metadata item can represent the “attached picture” frame defined by the ID3 tag specification with keyspace [`id3`](../avmetadatakeyspace/id3.md) and key [`id3MetadataKeyAttachedPicture`](../avmetadatakey/id3metadatakeyattachedpicture.md), a value that carries the image data, and extra attributes that include a description of the picture as carried in the ‘APIC’ frame of the ID3 tag.

## See Also

### Accessing values

- [`value`](value.md) — The value of the metadata item. *(deprecated)*
- [`stringValue`](stringvalue.md) — The value of the metadata item as a string. *(deprecated)*
- [`numberValue`](numbervalue.md) — The value of the metadata item as a number. *(deprecated)*
- [`dateValue`](datevalue.md) — The value of the metadata item as a date. *(deprecated)*
- [`dataValue`](datavalue.md) — The value of the metadata item as a data value. *(deprecated)*
