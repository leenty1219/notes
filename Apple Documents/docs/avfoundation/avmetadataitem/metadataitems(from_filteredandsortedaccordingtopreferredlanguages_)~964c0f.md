---
title: "metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)"
path: /documentation/avfoundation/avmetadataitem/metadataitems(from:filteredandsortedaccordingtopreferredlanguages:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitem/metadataitems(from:filteredandsortedaccordingtopreferredlanguages:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# metadataItems(from:filteredAndSortedAccordingToPreferredLanguages:)

*Type Method*

Returns metadata items whose locales match one of the specified language identifiers.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func metadataItems(from metadataItems: [AVMetadataItem], filteredAndSortedAccordingToPreferredLanguages preferredLanguages: [String]) -> [AVMetadataItem]
```

## Parameters

- `metadataItems`: The metadata items to filter.
- `preferredLanguages`: An array of [`NSString`](../../foundation/nsstring.md) objects, each of which contains a canonicalized IETF BCP 47 language identifier. The order of the identifiers in the array reflects the preferred language order, with the most preferred language being first in the array. Typically, you pass the user’s preferred languages by retrieving this array from the [`preferredLanguages`](../../foundation/nslocale/preferredlanguages.md) class method of [`NSLocale`](../../foundation/nslocale.md).

## Return Value

An array of metadata items that match the specified languages.

## See Also

### Filtering arrays of metadata items

- [`metadataItems(from:filteredByIdentifier:)`](metadataitems(from_filteredbyidentifier_)~b95b42.md) — Returns metadata items for the specified identifier.
- [`metadataItems(from:withKey:keySpace:)`](metadataitems(from_withkey_keyspace_)~25ad1b.md) — Returns metadata items that match a specified key or key space.
- [`metadataItems(from:with:)`](metadataitems(from_with_)~33572f.md) — Returns metadata items that match a specified locale.
- [`metadataItems(from:filteredBy:)`](metadataitems(from_filteredby_)~439d31.md) — Returns filtered metadata items.
