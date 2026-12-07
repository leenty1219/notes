---
title: "MKLocalSearch"
path: /documentation/mapkit/mklocalsearch
url: https://developer.apple.com/documentation/mapkit/mklocalsearch
kind: class
module: MapKit
platforms: "iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKLocalSearch

*Class*

A utility object for initiating map-based searches and processing the results.

**Availability:** iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class MKLocalSearch
```

## Overview

Use an [`MKLocalSearch`](mklocalsearch.md) object to execute a single search request. You might use this class to search for addresses or points of interest on the map. Upon completion of the request, the object delivers the results to the completion handler that you provide.

## Topics

### Creating a search request

- [`init(request:)`](mklocalsearch/init(request_)-12tf0~02cc1e.md) — Creates and returns a search object with the specified parameters.
- [`init(request:)`](mklocalsearch/init(request_)-9x8kn~5e1248.md) — Creates and returns a search object for fetching points of interest.
- [`MKLocalSearch.Request`](mklocalsearch/request.md) — The parameters to use when searching for points of interest on the map.
- [`MKLocalSearch.ResultType`](mklocalsearch/resulttype.md) — Options that indicate types of search results.

### Performing the search

- [`start(completionHandler:)`](mklocalsearch/start(completionhandler_)~6ce497.md) — Starts the search and delivers the results to the specified completion handler.
- [`MKLocalSearch.CompletionHandler`](mklocalsearch/completionhandler.md) — A completion handler block for a search operation.
- [`isSearching`](mklocalsearch/issearching.md) — A Boolean value that indicates whether the search is in progress.
- [`cancel()`](mklocalsearch/cancel().md) — Cancels an in-progress search operation.

### Getting search results

- [`MKLocalSearch.Response`](mklocalsearch/response.md) — The results from a map-based search.

### Initializers

- [`init(pointsOfInterestRequest:)`](mklocalsearch/init(pointsofinterestrequest_)~6f24e0.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Local search

- [Interacting with nearby points of interest](interacting-with-nearby-points-of-interest.md) — Provide automatic search completions for a partial search query, search the map for relevant locations nearby, and retrieve details for selected points of interest.
- [`MKLocalSearchRegionPriority`](mklocalsearchregionpriority.md) — A value that indicates the importance of the configured region.
- [`MKLocalSearch.ResultType`](mklocalsearch/resulttype.md) — Options that indicate types of search results.
- [`MKAddressFilter.Options`](mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`MKAddressFilter`](mkaddressfilter.md) — An object that filters which address options to include or exclude in search results.
- [`MKLocalSearchCompleter.ResultType`](mklocalsearchcompleter/resulttype.md) — Options that indicate types of search completions.
- [`MKLocalSearchCompleter`](mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalSearchCompletion`](mklocalsearchcompletion.md) — A fully formed string that completes a partial string.
- [`MKLocalPointsOfInterestRequest`](mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
