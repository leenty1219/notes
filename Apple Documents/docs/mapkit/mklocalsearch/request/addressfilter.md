---
title: "addressFilter"
path: /documentation/mapkit/mklocalsearch/request/addressfilter
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/request/addressfilter
kind: property
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# addressFilter

*Instance Property*

A filter that lists which address options to include or exclude in search results.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@NSCopying var addressFilter: MKAddressFilter? { get set }
```

## See Also

### Configuring the search parameters

- [`naturalLanguageQuery`](naturallanguagequery.md) — A string containing the desired search item.
- [`region`](region.md) — A map region that provides a hint as to where to search.
- [`physicalFeature`](../resulttype/physicalfeature.md) — A value that indicates that search results include physical features.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists point-of-interest categories to include or exclude in search results.
- [`regionPriority`](regionpriority.md) — A value that indicates the importance of the configured region.
- [`resultTypes`](resulttypes.md) — The types of items to include in the search results.
- [`MKLocalSearch.Request.ResultType`](resulttype.md) — Options that indicate types of search results.
