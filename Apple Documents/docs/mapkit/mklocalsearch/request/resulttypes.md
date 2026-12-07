---
title: "resultTypes"
path: /documentation/mapkit/mklocalsearch/request/resulttypes
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/request/resulttypes
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# resultTypes

*Instance Property*

The types of items to include in the search results.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var resultTypes: MKLocalSearch.ResultType { get set }
```

## See Also

### Configuring the search parameters

- [`addressFilter`](addressfilter.md) — A filter that lists which address options to include or exclude in search results.
- [`naturalLanguageQuery`](naturallanguagequery.md) — A string containing the desired search item.
- [`region`](region.md) — A map region that provides a hint as to where to search.
- [`physicalFeature`](../resulttype/physicalfeature.md) — A value that indicates that search results include physical features.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists point-of-interest categories to include or exclude in search results.
- [`regionPriority`](regionpriority.md) — A value that indicates the importance of the configured region.
- [`MKLocalSearch.Request.ResultType`](resulttype.md) — Options that indicate types of search results.
