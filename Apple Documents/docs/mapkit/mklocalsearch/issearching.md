---
title: "isSearching"
path: /documentation/mapkit/mklocalsearch/issearching
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/issearching
kind: property
module: MapKit
platforms: "iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# isSearching

*Instance Property*

A Boolean value that indicates whether the search is in progress.

**Availability:** iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var isSearching: Bool { get }
```

## Discussion

The search object sets the value of this property to [`true`](../../swift/true.md) when you initiate a search. It remains in that state until the search object delivers search results (or an appropriate error), at which time the search object sets the value of the property to [`false`](../../swift/false.md).

## See Also

### Performing the search

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Starts the search and delivers the results to the specified completion handler.
- [`MKLocalSearch.CompletionHandler`](completionhandler.md) — A completion handler block for a search operation.
- [`cancel()`](cancel().md) — Cancels an in-progress search operation.
