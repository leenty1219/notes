---
title: "metadataItems(from:filteredBy:)"
path: /documentation/avfoundation/avmetadataitem/metadataitems(from:filteredby:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/metadataitems(from:filteredby:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# metadataItems(from:filteredBy:)

*Type Method*

Returns filtered metadata items.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func metadataItems(from metadataItems: [AVMetadataItem], filteredBy metadataItemFilter: AVMetadataItemFilter) -> [AVMetadataItem]
```

## Parameters

- `metadataItems`: The metadata items to filter.
- `metadataItemFilter`: The metadata item filter to apply.

## Return Value

The filtered array of metadata items.

## See Also

### Filtering arrays of metadata items

- [`metadataItems(from:filteredByIdentifier:)`](metadataitems(from_filteredbyidentifier_)~b95b42.md) — Returns metadata items for the specified identifier.
- [`metadataItems(from:withKey:keySpace:)`](metadataitems(from_withkey_keyspace_)~25ad1b.md) — Returns metadata items that match a specified key or key space.
- [`metadataItems(from:with:)`](metadataitems(from_with_)~33572f.md) — Returns metadata items that match a specified locale.
- [`metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)`](metadataitems(from_filteredandsortedaccordingtopreferredlanguages_)~964c0f.md) — Returns metadata items whose locales match one of the specified language identifiers.
