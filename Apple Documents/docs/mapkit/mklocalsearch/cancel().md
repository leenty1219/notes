---
title: "cancel()"
path: /documentation/mapkit/mklocalsearch/cancel()
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/cancel()
kind: method
module: MapKit
platforms: "iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# cancel()

*Instance Method*

Cancels an in-progress search operation.

**Availability:** iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
func cancel()
```

## Discussion

If no search operation is in progress, this method does nothing.

## See Also

### Performing the search

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Starts the search and delivers the results to the specified completion handler.
- [`MKLocalSearch.CompletionHandler`](completionhandler.md) — A completion handler block for a search operation.
- [`isSearching`](issearching.md) — A Boolean value that indicates whether the search is in progress.
