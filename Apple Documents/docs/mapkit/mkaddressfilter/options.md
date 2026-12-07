---
title: "MKAddressFilter.Options"
path: /documentation/mapkit/mkaddressfilter/options
url: https://developer.apple.com/documentation/mapkit/mkaddressfilter/options
kind: struct
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MKAddressFilter.Options

*Structure*

A structure that contains options for filtering results in a search.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct Options
```

## Topics

### Creating a filter result

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md) — Creates a filter options object.

### Getting search filter options

- [`administrativeArea`](options/administrativearea.md) — The primary administrative divisions of countries or regions.
- [`country`](options/country.md) — Countries and regions.
- [`locality`](options/locality.md) — Local administrative divisions, postal cities, and populated places.
- [`postalCode`](options/postalcode.md) — An address code for mail sorting and delivery.
- [`subAdministrativeArea`](options/subadministrativearea.md) — The secondary administrative divisions of countries or regions.
- [`subLocality`](options/sublocality.md) — Local administrative subdivisions, postal city subdistricts, and neighborhoods.
- [`administrativeArea`](options/administrativearea.md) — The primary administrative divisions of countries or regions.
- [`country`](options/country.md) — Countries and regions.
- [`locality`](options/locality.md) — Local administrative divisions, postal cities, and populated places.
- [`postalCode`](options/postalcode.md) — An address code for mail sorting and delivery.
- [`subAdministrativeArea`](options/subadministrativearea.md) — The secondary administrative divisions of countries or regions.
- [`subLocality`](options/sublocality.md) — Local administrative subdivisions, postal city subdistricts, and neighborhoods.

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
- [`MKAddressFilter`](../mkaddressfilter.md) — An object that filters which address options to include or exclude in search results.
- [`MKLocalSearchCompleter.ResultType`](../mklocalsearchcompleter/resulttype.md) — Options that indicate types of search completions.
- [`MKLocalSearchCompleter`](../mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalSearchCompletion`](../mklocalsearchcompletion.md) — A fully formed string that completes a partial string.
- [`MKLocalPointsOfInterestRequest`](../mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
