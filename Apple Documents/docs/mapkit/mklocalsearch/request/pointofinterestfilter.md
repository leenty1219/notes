---
title: "pointOfInterestFilter"
path: /documentation/mapkit/mklocalsearch/request/pointofinterestfilter
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/request/pointofinterestfilter
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# pointOfInterestFilter

*Instance Property*

A filter that lists point-of-interest categories to include or exclude in search results.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var pointOfInterestFilter: MKPointOfInterestFilter? { get set }
```

## See Also

### Configuring the search parameters

- [`addressFilter`](addressfilter.md) — A filter that lists which address options to include or exclude in search results.
- [`naturalLanguageQuery`](naturallanguagequery.md) — A string containing the desired search item.
- [`region`](region.md) — A map region that provides a hint as to where to search.
- [`physicalFeature`](../resulttype/physicalfeature.md) — A value that indicates that search results include physical features.
- [`regionPriority`](regionpriority.md) — A value that indicates the importance of the configured region.
- [`resultTypes`](resulttypes.md) — The types of items to include in the search results.
- [`MKLocalSearch.Request.ResultType`](resulttype.md) — Options that indicate types of search results.
