---
title: "MKLocalSearchCompletion"
path: /documentation/mapkit/mklocalsearchcompletion
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompletion
kind: class
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# MKLocalSearchCompletion

*Class*

A fully formed string that completes a partial string.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
class MKLocalSearchCompletion
```

## Overview

You don’t create instances of this class directly. Instead, you use an [`MKLocalSearchCompleter`](mklocalsearchcompleter.md) to initiate a search based on a set of partial search strings. That object stores any matches in its results property. Retrieve any `MKLocalSearchCompletion` objects from that property and display the search terms in your interface, or use one to initiate a search for content based on that search term.

When displaying text completions for a partial search term in your user interface, you might want to use a bold version of a font or add some other highlighting to the portion of the completion string that causes it to match the partial search term. To help you add this styling, the completion object includes highlight ranges for the title and subtitle strings.

## Topics

### Getting the search completions

- [`title`](mklocalsearchcompletion/title.md) — The title string associated with the point of interest.
- [`subtitle`](mklocalsearchcompletion/subtitle.md) — The subtitle (if any) associated with the point of interest.
- [`titleHighlightRanges`](mklocalsearchcompletion/titlehighlightranges.md) — The ranges of characters to highlight in the title string.
- [`subtitleHighlightRanges`](mklocalsearchcompletion/subtitlehighlightranges.md) — The ranges of characters to highlight in the subtitle string.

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
- [`MKLocalSearch`](mklocalsearch.md) — A utility object for initiating map-based searches and processing the results.
- [`MKAddressFilter.Options`](mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`MKAddressFilter`](mkaddressfilter.md) — An object that filters which address options to include or exclude in search results.
- [`MKLocalSearchCompleter.ResultType`](mklocalsearchcompleter/resulttype.md) — Options that indicate types of search completions.
- [`MKLocalSearchCompleter`](mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalPointsOfInterestRequest`](mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
