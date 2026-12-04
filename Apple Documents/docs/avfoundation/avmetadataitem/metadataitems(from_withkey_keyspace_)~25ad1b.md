---
title: "metadataItems(from:withKey:keySpace:)"
path: /documentation/avfoundation/avmetadataitem/metadataitems(from:withkey:keyspace:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/metadataitems(from:withkey:keyspace:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# metadataItems(from:withKey:keySpace:)

*Type Method*

Returns metadata items that match a specified key or key space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func metadataItems(from metadataItems: [AVMetadataItem], withKey key: Any?, keySpace: AVMetadataKeySpace?) -> [AVMetadataItem]
```

## Parameters

- `metadataItems`: The metadata items to filter.
- `key`: The key of the metadata items to retrieve, or `nil` if you don’t want to filter by key.
- `keySpace`: The key space of the metadata items to retrieve, or `nil` if you don’t want to filter by key space.

## Return Value

An array of metadata items that match the specified key and key space.

## See Also

### Filtering arrays of metadata items

- [`metadataItems(from:filteredByIdentifier:)`](metadataitems(from_filteredbyidentifier_)~b95b42.md) — Returns metadata items for the specified identifier.
- [`metadataItems(from:with:)`](metadataitems(from_with_)~33572f.md) — Returns metadata items that match a specified locale.
- [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) — Returns metadata items whose locales match one of the specified language identifiers.
- [`metadataItems(from:filteredBy:)`](metadataitems(from_filteredby_)~439d31.md) — Returns filtered metadata items.
