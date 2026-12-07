---
title: "metadata"
path: /documentation/avfoundation/avcompositiontrack/metadata
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/metadata
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# metadata

*Instance Property*

An array of metadata items for all metadata identifiers that have a value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var metadata: [AVMetadataItem] { get }
```

## Discussion

You can filter the array of metadata items according to language using the [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) method. Filter the results by identifier using the [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) method.

## See Also

### Accessing metadata

- [`commonMetadata`](commonmetadata.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](availablemetadataformats.md) — An array of metadata formats available for the track.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns metadata items that a track contains for the specified format.
