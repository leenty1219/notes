---
title: "isLoading"
path: /documentation/mapkit/mkmapsnapshotter/isloading
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/isloading
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# isLoading

*Instance Property*

A Boolean value that indicates whether the snapshotter is generating an image.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var isLoading: Bool { get }
```

## See Also

### Generating a snapshot

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Submits the request to create a snapshot and delivers the results to the specified block.
- [`start(with:completionHandler:)`](start(with_completionhandler_)~afebb8.md) — Submits the request to create a snapshot and executes the resulting block on the specified queue.
- [`MKMapSnapshotter.CompletionHandler`](completionhandler.md) — A block that processes the results of a snapshot request.
- [`cancel()`](cancel().md) — Cancels the request to create a snapshot.
