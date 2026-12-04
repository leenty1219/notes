---
title: "commonMetadata"
path: /documentation/avfoundation/avmediaselectionoption/commonmetadata
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption/commonmetadata
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# commonMetadata

*Instance Property*

An array of metadata items for each common metadata key for which a value is available.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var commonMetadata: [AVMetadataItem] { get }
```

## Discussion

You can filter the array of [`AVMetadataItem`](../avmetadataitem.md) objects according to locale using [`metadataItems(from:with:)`](../avmetadataitem/metadataitems(from_with_)~33572f.md), key using [`metadataItems(from:withKey:keySpace:)`](../avmetadataitem/metadataitems(from_withkey_keyspace_)~25ad1b.md), or language using [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](../avmetadataitem/metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md).

Clients that are filtering media selection options by language should be prepared to handle cases in which the [`extendedLanguageTag`](extendedlanguagetag.md) property value is `nil`. Further, they should be prepared to handle cases in which an `extendedLanguageTag` is present but indicates that the language is “undetermined” (a language value of @“und”, as defined in ISO 639-2).

## See Also

### Managing metadata

- [`availableMetadataFormats`](availablemetadataformats.md) — The metadata formats that contain metadata associated with the option.
- [`metadata(forFormat:)`](metadata(forformat_)~5ca7e9.md) — Returns an array of metadata items—one for each metadata item in the container of a given format.
