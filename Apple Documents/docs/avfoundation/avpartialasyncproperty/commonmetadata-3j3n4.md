---
title: "commonMetadata"
path: /documentation/avfoundation/avpartialasyncproperty/commonmetadata-3j3n4
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/commonmetadata-3j3n4
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# commonMetadata

*Type Property*

The metadata items that an asset contains for common metadata identifiers.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var commonMetadata: AVAsyncProperty<Root, [AVMetadataItem]> { get }
```

## Mentioned in

- [Retrieving media metadata](../retrieving-media-metadata.md)

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The value contains an array of metadata items that contain an [`identifier`](../avmetadataitem/identifier.md) value from the set of Common Metadata Identifiers.

You can filter items in this array according to language by calling [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md), or by identifier by calling [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md).

## See Also

### Loading metadata

- [`metadata`](metadata-16qej.md) — The metadata items that an asset contains for all metadata identifiers.
- [`availableMetadataFormats`](availablemetadataformats-4yiq8.md) — The formats of metadata that an asset contains.
- [`loadMetadata(for:completionHandler:)`](../avasset/loadmetadata(for_completionhandler_)~44ee51.md) — Loads an array of metadata items that the asset contains for the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the creation date of an asset.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
