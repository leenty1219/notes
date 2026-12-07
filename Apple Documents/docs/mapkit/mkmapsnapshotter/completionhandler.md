---
title: "MKMapSnapshotter.CompletionHandler"
path: /documentation/mapkit/mkmapsnapshotter/completionhandler
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/completionhandler
kind: typealias
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapSnapshotter.CompletionHandler

*Type Alias*

A block that processes the results of a snapshot request.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CompletionHandler = (MKMapSnapshotter.Snapshot?, (any Error)?) -> Void
```

## Parameters

- `snapshot`: The image data that the snapshotter generates, or `nil` if an error occurs.
- `error`: The error that occurs, or `nil` if the framework generates the snapshot successfully.

## See Also

### Generating a snapshot

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Submits the request to create a snapshot and delivers the results to the specified block.
- [`start(with:completionHandler:)`](start(with_completionhandler_)~afebb8.md) — Submits the request to create a snapshot and executes the resulting block on the specified queue.
- [`cancel()`](cancel().md) — Cancels the request to create a snapshot.
- [`isLoading`](isloading.md) — A Boolean value that indicates whether the snapshotter is generating an image.
