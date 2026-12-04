---
title: "getSnapshotWithCompletionHandler(_:)"
path: /documentation/mapkit/mklookaroundsnapshotter/getsnapshotwithcompletionhandler(_:)
url: https://developer.apple.com/documentation/mapkit/mklookaroundsnapshotter/getsnapshotwithcompletionhandler(_:)
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# getSnapshotWithCompletionHandler(_:)

*Instance Method*

Requests a new snapshot and calls the completion handler you provide.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func getSnapshotWithCompletionHandler(_ completionHandler: @escaping @MainActor @Sendable (MKLookAroundSnapshotter.Snapshot?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
var snapshot: MKLookAroundSnapshotter.Snapshot { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completionHandler`: A completion handler the framework calls to indicate the success or failure of the snapshot request.

## See Also

### Starting and stopping a snapshot

- [`cancel()`](cancel().md) — Cancels an in-progress snapshot request.
