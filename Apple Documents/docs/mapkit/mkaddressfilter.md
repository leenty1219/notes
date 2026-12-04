---
title: "MKAddressFilter"
path: /documentation/mapkit/mkaddressfilter
url: https://developer.apple.com/documentation/mapkit/mkaddressfilter
kind: class
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MKAddressFilter

*Class*

An object that filters which address options to include or exclude in search results.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class MKAddressFilter
```

## Overview

Use this object to filter search results by criteria, such as country, region, and municipality. See [`MKAddressFilter.Options`](mkaddressfilter/options.md) for more information.

## Topics

### Creating a filter

- [`init(excluding:)`](mkaddressfilter/init(excluding_)~c4b0ea.md) — Creates an address filter with options for excluding results in a search.
- [`init(including:)`](mkaddressfilter/init(including_)~36123f.md) — Creates an address filter with options for including results in a search.

### Filtering results

- [`MKAddressFilter.Options`](mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`excludingAll`](mkaddressfilter/excludingall.md) — A list of categories to exclude from a search.
- [`includingAll`](mkaddressfilter/includingall.md) — A list of categories to include in a search.
- [`excludes(_:)`](mkaddressfilter/excludes(__)~b0de2c.md) — Indicates whether options are excluded from filtering.
- [`includes(_:)`](mkaddressfilter/includes(__)~45cf49.md) — Indicates whether options are included for filtering.

### Initializers

- [`init(coder:)`](mkaddressfilter/init(coder_)~4dd5ba.md)
- [`init(excludingOptions:)`](mkaddressfilter/init(excludingoptions_)~2344dd.md)
- [`init(includingOptions:)`](mkaddressfilter/init(includingoptions_)~4c5f39.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Local search

- [Interacting with nearby points of interest](interacting-with-nearby-points-of-interest.md) — Provide automatic search completions for a partial search query, search the map for relevant locations nearby, and retrieve details for selected points of interest.
- [`MKLocalSearchRegionPriority`](mklocalsearchregionpriority.md) — A value that indicates the importance of the configured region.
- [`MKLocalSearch.ResultType`](mklocalsearch/resulttype.md) — Options that indicate types of search results.
- [`MKLocalSearch`](mklocalsearch.md) — A utility object for initiating map-based searches and processing the results.
- [`MKAddressFilter.Options`](mkaddressfilter/options.md) — A structure that contains options for filtering results in a search.
- [`MKLocalSearchCompleter.ResultType`](mklocalsearchcompleter/resulttype.md) — Options that indicate types of search completions.
- [`MKLocalSearchCompleter`](mklocalsearchcompleter.md) — A utility object for generating a list of completion strings based on a partial search string that you provide.
- [`MKLocalSearchCompletion`](mklocalsearchcompletion.md) — A fully formed string that completes a partial string.
- [`MKLocalPointsOfInterestRequest`](mklocalpointsofinterestrequest.md) — A structured request to use when searching for points of interest.
