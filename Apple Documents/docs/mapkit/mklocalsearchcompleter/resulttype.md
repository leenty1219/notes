---
title: "MKLocalSearchCompleter.ResultType"
path: /documentation/mapkit/mklocalsearchcompleter/resulttype
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/resulttype
kind: struct
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# MKLocalSearchCompleter.ResultType

*Structure*

Options that indicate types of search completions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ResultType
```

## Topics

### Type properties

- [`address`](resulttype/address.md) — A value that indicates that the search completer includes address completions in the result.
- [`pointOfInterest`](resulttype/pointofinterest.md) — A value that indicates that the search completer includes point-of-interest completions in the result.
- [`physicalFeature`](resulttype/physicalfeature.md) — A value that indicates that the search completer includes physical feature completions in the result.
- [`query`](resulttype/query.md) — A value that indicates that the search completer includes query completions in the result.

### Initializers

- [`init(rawValue:)`](resulttype/init(rawvalue_)~856649.md) — Creates a direction transport type using a raw unsigned integer value.
- [`address`](resulttype/address.md) — A value that indicates that the search completer includes address completions in the result.
- [`pointOfInterest`](resulttype/pointofinterest.md) — A value that indicates that the search completer includes point-of-interest completions in the result.
- [`physicalFeature`](resulttype/physicalfeature.md) — A value that indicates that the search completer includes physical feature completions in the result.
- [`query`](resulttype/query.md) — A value that indicates that the search completer includes query completions in the result.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Local search

- [Interacting with nearby points of interest](../interacting-with-nearby-points-of-interest.md) — Provide automatic search completions for a partial search query, search the map for relevant locations nearby, and retrieve details for selected points of interest.
- [`MKLocalSearchRegionPriority`](../mklocalsearchregionpriority.md) — A value that indicates the importance of the configured region.
- [`MKLocalSearch.ResultType`](../mklocalsearch/resulttype.md) — Options that indicate types of search results.
- [`MKLocalSearch`](../mklocalsearch.md) — A utility object for initiating map-based searches and processing the results.
- [`MKAddressFilter.Options`](../mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`MKAddressFilter`](../mkaddressfilter.md) — An object that filters which address options to include or exclude in search results.
- [`MKLocalSearchCompleter`](../mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalSearchCompletion`](../mklocalsearchcompletion.md) — A fully formed string that completes a partial string.
- [`MKLocalPointsOfInterestRequest`](../mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
