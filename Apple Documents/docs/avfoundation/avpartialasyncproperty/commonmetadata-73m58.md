---
title: "commonMetadata"
path: /documentation/avfoundation/avpartialasyncproperty/commonmetadata-73m58
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/commonmetadata-73m58
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# commonMetadata

*Type Property*

An array of metadata items for all common metadata keys that have a value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var commonMetadata: AVAsyncProperty<Root, [AVMetadataItem]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

You can filter the array of metadata items according to language using the [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) method. Filter the results by identifier using the [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) method.

## See Also

### Loading metadata

- [`metadata`](metadata-6e14c.md) — An array of metadata items for all metadata identifiers that have a value.
- [`availableMetadataFormats`](availablemetadataformats-5p9xg.md) — An array of metadata formats available for the track.
- [`loadMetadata(for:completionHandler:)`](../avassettrack/loadmetadata(for_completionhandler_)~44ee51.md) — Loads metadata items that a track contains for the specified format.
