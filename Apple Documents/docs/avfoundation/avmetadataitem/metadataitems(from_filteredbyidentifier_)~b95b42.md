---
title: "metadataItems(from:filteredByIdentifier:)"
path: /documentation/avfoundation/avmetadataitem/metadataitems(from:filteredbyidentifier:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/metadataitems(from:filteredbyidentifier:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# metadataItems(from:filteredByIdentifier:)

*Type Method*

Returns metadata items for the specified identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func metadataItems(from metadataItems: [AVMetadataItem], filteredByIdentifier identifier: AVMetadataIdentifier) -> [AVMetadataItem]
```

## Parameters

- `metadataItems`: The metadata items to filter.
- `identifier`: The identifier of the metadata items to retrieve.

## Return Value

An array of metadata items that match the specified identifier.

## Mentioned in

- [Retrieving media metadata](../retrieving-media-metadata.md)

## See Also

### Filtering arrays of metadata items

- [`metadataItems(from:withKey:keySpace:)`](metadataitems(from_withkey_keyspace_)~25ad1b.md) — Returns metadata items that match a specified key or key space.
- [`metadataItems(from:with:)`](metadataitems(from_with_)~33572f.md) — Returns metadata items that match a specified locale.
- [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) — Returns metadata items whose locales match one of the specified language identifiers.
- [`metadataItems(from:filteredBy:)`](metadataitems(from_filteredby_)~439d31.md) — Returns filtered metadata items.
