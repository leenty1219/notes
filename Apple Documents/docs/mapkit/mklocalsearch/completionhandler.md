---
title: "MKLocalSearch.CompletionHandler"
path: /documentation/mapkit/mklocalsearch/completionhandler
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/completionhandler
kind: typealias
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKLocalSearch.CompletionHandler

*Type Alias*

A completion handler block for a search operation.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CompletionHandler = (MKLocalSearch.Response?, (any Error)?) -> Void
```

## Discussion

This block takes two parameters:

- The `response` parameter contains the search results. If an error occurs, this parameter is `nil` and the framework provides an appropriate error object in the `error` parameter.
- The `error` parameter is `nil` if the search is successful. If an error occurs during the operation, the framework sets this parameter to an appropriate error object.

This block has no return value.

## See Also

### Performing the search

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Starts the search and delivers the results to the specified completion handler.
- [`isSearching`](issearching.md) — A Boolean value that indicates whether the search is in progress.
- [`cancel()`](cancel().md) — Cancels an in-progress search operation.
