---
title: "addressFilter"
path: /documentation/mapkit/mklocalsearchcompleter/addressfilter
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/addressfilter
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

### Specifying the query attributes

- [`queryFragment`](queryfragment.md) — The search string that you want completions for.
- [`region`](region.md) — The region that defines the geographic scope of the search.
- [`regionPriority`](regionpriority.md) — A value that indicates the importance of the configured region.
- [`resultTypes`](resulttypes.md) — The types of search completions to include.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists point of interest categories to include or exclude in the search.
- [`filterType`](filtertype-swift.property.md) — The filter options for the search results. *(deprecated)*
- [`MKLocalSearchCompleter.FilterType`](filtertype-swift.enum.md) — Constants indicating the types of search completions to return. *(deprecated)*
- [`MKLocalSearchCompleter.ResultType`](resulttype.md) — Options that indicate types of search completions.
