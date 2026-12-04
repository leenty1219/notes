---
title: "metadata"
path: /documentation/avfoundation/avcomposition/metadata
url: https://developer.apple.com/documentation/avfoundation/avcomposition/metadata
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# metadata

*Instance Property*

An array of metadata items for all metadata identifiers for which a value is available.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var metadata: [AVMetadataItem] { get }
```

## Discussion

You can filter the metadata items by language using the [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) method, or by identifier with the [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) method.

## See Also

### Accessing metadata

- [`commonMetadata`](commonmetadata.md) — The metadata items an asset contains for common metadata identifiers that provide a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats this asset contains.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items from the container with the specified format.
- [`creationDate`](creationdate.md) — A metadata item that indicates the asset’s creation date.
- [`lyrics`](lyrics.md) — The lyrics of the asset in a language suitable for the current locale.
