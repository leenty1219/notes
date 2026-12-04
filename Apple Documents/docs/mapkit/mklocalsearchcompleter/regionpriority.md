---
title: "regionPriority"
path: /documentation/mapkit/mklocalsearchcompleter/regionpriority
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/regionpriority
kind: property
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# regionPriority

*Instance Property*

A value that indicates the importance of the configured region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var regionPriority: MKLocalSearchRegionPriority { get set }
```

## See Also

### Specifying the query attributes

- [`addressFilter`](addressfilter.md) — A filter that lists which address options to include or exclude in search results.
- [`queryFragment`](queryfragment.md) — The search string that you want completions for.
- [`region`](region.md) — The region that defines the geographic scope of the search.
- [`resultTypes`](resulttypes.md) — The types of search completions to include.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists point of interest categories to include or exclude in the search.
- [`filterType`](filtertype-swift.property.md) — The filter options for the search results. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType`](filtertype-swift.enum.md) — Constants indicating the types of search completions to return. *(deprecated)*
- [`MKLocalSearchCompleter.ResultType`](resulttype.md) — Options that indicate types of search completions.
