---
title: "resultTypes"
path: /documentation/mapkit/mklocalsearchcompleter/resulttypes
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/resulttypes
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# resultTypes

*Instance Property*

The types of search completions to include.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var resultTypes: MKLocalSearchCompleter.ResultType { get set }
```

## See Also

### Specifying the query attributes

- [`addressFilter`](addressfilter.md) — A filter that lists which address options to include or exclude in search results.
- [`queryFragment`](queryfragment.md) — The search string that you want completions for.
- [`region`](region.md) — The region that defines the geographic scope of the search.
- [`regionPriority`](regionpriority.md) — A value that indicates the importance of the configured region.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists point of interest categories to include or exclude in the search.
- [`filterType`](filtertype-swift.property.md) — The filter options for the search results. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType`](filtertype-swift.enum.md) — Constants indicating the types of search completions to return. *(deprecated)*
- [`MKLocalSearchCompleter.ResultType`](resulttype.md) — Options that indicate types of search completions.
