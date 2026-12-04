---
title: "metadataItems(from:with:)"
path: /documentation/avfoundation/avmetadataitem/metadataitems(from:with:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/metadataitems(from:with:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# metadataItems(from:with:)

*Type Method*

Returns metadata items that match a specified locale.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func metadataItems(from metadataItems: [AVMetadataItem], with locale: Locale) -> [AVMetadataItem]
```

## Parameters

- `metadataItems`: The metadata items to filter.
- `locale`: The locale of the metadata items to retrieve.

## Return Value

An array of metadata items that match the specified key and key space.

## See Also

### Filtering arrays of metadata items

- [`metadataItems(from:filteredByIdentifier:)`](metadataitems(from_filteredbyidentifier_)~b95b42.md) — Returns metadata items for the specified identifier.
- [`metadataItems(from:withKey:keySpace:)`](metadataitems(from_withkey_keyspace_)~25ad1b.md) — Returns metadata items that match a specified key or key space.
- [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) — Returns metadata items whose locales match one of the specified language identifiers.
- [`metadataItems(from:filteredBy:)`](metadataitems(from_filteredby_)~439d31.md) — Returns filtered metadata items.
