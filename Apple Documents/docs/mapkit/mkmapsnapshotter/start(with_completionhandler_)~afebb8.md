---
title: "start(with:completionHandler:)"
path: /documentation/mapkit/mkmapsnapshotter/start(with:completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/start(with:completionhandler:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# start(with:completionHandler:)

*Instance Method*

Submits the request to create a snapshot and executes the resulting block on the specified queue.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
func start(with queue: dispatch_queue_t, completionHandler: @escaping @Sendable (MKMapSnapshotter.Snapshot?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func start(with queue: dispatch_queue_t) async throws -> MKMapSnapshotter.Snapshot
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `queue`: The dispatch queue on which to execute the block that the `completionHandler` parameter specifies.
- `completionHandler`: The block to call with the resulting snapshot. This block can’t be `nil`.

## Discussion

Call this method to begin generating a snapshot image based on the specified parameters. This method executes the request asynchronously. When rendering is complete, the snapshotter delivers the results to your block on the dispatch queue in the `queue` parameter.

The snapshotter delivers the final image to your app only when it’s running in the foreground. The snapshotter needs to render the final image while your app is in the foreground. If you start generating a snapshot while the app is in the background, or if your app moves to the background while a snapshot is in progress, this behavior delays the delivery of the snapshot until your app returns to the foreground.

In macOS, this method creates both standard and high-resolution representations of the map data and includes both in the returned image object. In iOS, you need to specify the image scale you want using the snapshot options, which defaults to the scale on the current device.

## See Also

### Generating a snapshot

- [`start(completionHandler:)`](start(completionhandler_)~6ce497.md) — Submits the request to create a snapshot and delivers the results to the specified block.
- [`MKMapSnapshotter.CompletionHandler`](completionhandler.md) — A block that processes the results of a snapshot request.
- [`cancel()`](cancel().md) — Cancels the request to create a snapshot.
- [`isLoading`](isloading.md) — A Boolean value that indicates whether the snapshotter is generating an image.
