---
title: "MKLocalSearchRegionPriority"
path: /documentation/mapkit/mklocalsearchregionpriority
url: https://developer.apple.com/documentation/mapkit/mklocalsearchregionpriority
kind: enum
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MKLocalSearchRegionPriority

*Enumeration*

A value that indicates the importance of the configured region.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum MKLocalSearchRegionPriority
```

## Topics

### Setting region priority

- [`MKLocalSearchRegionPriority.default`](mklocalsearchregionpriority/default.md) — A value indicating that the results can originate from outside the specified region.
- [`MKLocalSearchRegionPriority.required`](mklocalsearchregionpriority/required.md) — A value indicating that no results can originate from outside the specified region.

### Initializers

- [`init(rawValue:)`](mklocalsearchregionpriority/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Local search

- [Interacting with nearby points of interest](interacting-with-nearby-points-of-interest.md) — Provide automatic search completions for a partial search query, search the map for relevant locations nearby, and retrieve details for selected points of interest.
- [`MKLocalSearch.ResultType`](mklocalsearch/resulttype.md) — Options that indicate types of search results.
- [`MKLocalSearch`](mklocalsearch.md) — A utility object for initiating map-based searches and processing the results.
- [`MKAddressFilter.Options`](mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`MKAddressFilter`](mkaddressfilter.md) — An object that filters which address options to include or exclude in search results.
- [`MKLocalSearchCompleter.ResultType`](mklocalsearchcompleter/resulttype.md) — Options that indicate types of search completions.
- [`MKLocalSearchCompleter`](mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalSearchCompletion`](mklocalsearchcompletion.md) — A fully formed string that completes a partial string.
- [`MKLocalPointsOfInterestRequest`](mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
