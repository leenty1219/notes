---
title: "query"
path: /documentation/mapkit/mklocalsearchcompleter/resulttype/query
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/resulttype/query
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# query

*Type Property*

A value that indicates that the search completer includes query completions in the result.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var query: MKLocalSearchCompleter.ResultType { get }
```

## Discussion

For example, the search string `cof` yields a completion for *coffee*.

## See Also

### Type properties

- [`address`](address.md) — A value that indicates that the search completer includes address completions in the result.
- [`pointOfInterest`](pointofinterest.md) — A value that indicates that the search completer includes point-of-interest completions in the result.
- [`physicalFeature`](physicalfeature.md) — A value that indicates that the search completer includes physical feature completions in the result.
