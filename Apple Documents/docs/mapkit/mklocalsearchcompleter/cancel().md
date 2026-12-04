---
title: "cancel()"
path: /documentation/mapkit/mklocalsearchcompleter/cancel()
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompleter/cancel()
kind: method
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# cancel()

*Instance Method*

Cancels an in-progress search operation.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
func cancel()
```

## Discussion

If a search operation is in progress, this method attempts to cancel it. If cancellation is successful, the search completer doesn’t notify its delegate. If no search operation is in progress, this method does nothing.

## See Also

### Canceling the query

- [`isSearching`](issearching.md) — A Boolean value that indicates whether a search operation is in progress.
