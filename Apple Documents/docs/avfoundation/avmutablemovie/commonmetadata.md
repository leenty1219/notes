---
title: "commonMetadata"
path: /documentation/avfoundation/avmutablemovie/commonmetadata
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/commonmetadata
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# commonMetadata

*Instance Property*

The metadata items an asset contains for common metadata identifiers that provide a value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var commonMetadata: [AVMetadataItem] { get }
```

## Discussion

This property value is an array of metadata items, one for each metadata key from the common key space for which the asset has an available value. You can use the various class methods provided by [`AVMetadataItem`](../avmetadataitem.md), such as [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) or [`metadataItems(from:with:)`](../avmetadataitem/metadataitems(from_with_)~33572f.md) to filter the array to the specific items of interest.

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — An array of metadata items for all metadata identifiers for which a value is available.
- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats this asset contains.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the asset’s creation date.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
