---
title: "metadata(forFormat:)"
path: /documentation/avfoundation/avmutablemovie/metadata(forformat:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/metadata(forformat:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# metadata(forFormat:)

*Instance Method*

Returns an array of metadata items from the container with the specified format.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func metadata(forFormat format: AVMetadataFormat) -> [AVMetadataItem]
```

## Parameters

- `format`: The metadata format for which you want items.

## Return Value

An array of [`AVMetadataItem`](../avmetadataitem.md) objects, one for each metadata item in the container of the specified format, or an empty array if there is no metadata for the specified format.

## Discussion

You can filter the array to the specific items of interest using the class methods provided by [`AVMetadataItem`](../avmetadataitem.md), like [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) or [`metadataItems(from:with:)`](../avmetadataitem/metadataitems(from_with_)~33572f.md).

You can call this method without blocking the current thread after you’ve asynchronously loaded the [`availableMetadataFormats`](../avasset/availablemetadataformats.md) property.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`commonMetadata`](commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats this asset contains.
- [`creationDate`](creationdate.md) — A metadata item that indicates the asset’s creation date.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
