---
title: "metadata(forFormat:)"
path: /documentation/avfoundation/avasset/metadata(forformat:)
url: https://developer.apple.com/documentation/avfoundation/avasset/metadata(forformat:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# metadata(forFormat:)

*Instance Method*

Returns an array of metadata items from the container with the specified format.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
func metadata(forFormat format: AVMetadataFormat) -> [AVMetadataItem]
```

## Parameters

- `format`: The metadata format for which you want items.

## Return Value

An array of [`AVMetadataItem`](../avmetadataitem.md) objects, one for each metadata item in the container of the specified format, or an empty array if there is no metadata for the specified format.

## Discussion

You can filter the array to the specific items of interest using the class methods provided by [`AVMetadataItem`](../avmetadataitem.md), like [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) or [`metadataItems(from:with:)`](../avmetadataitem/metadataitems(from_with_)~33572f.md).

You can call this method without blocking the current thread after you’ve asynchronously loaded the [`availableMetadataFormats`](availablemetadataformats.md) property.
