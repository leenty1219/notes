---
title: "metadata"
path: /documentation/avfoundation/avassettrack/metadata
url: https://developer.apple.com/documentation/avfoundation/avassettrack/metadata
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# metadata

*Instance Property*

An array of metadata items for all metadata identifiers that have a value.

**Availability:** iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
var metadata: [AVMetadataItem] { get }
```

## Discussion

You can filter the array of metadata items according to language using the [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) method. Filter the results by identifier using the [`metadataItems(from:filteredByIdentifier:)`](../avmetadataitem/metadataitems(from_filteredbyidentifier_)~b95b42.md) method.
