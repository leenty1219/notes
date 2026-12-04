---
title: "getSceneWithCompletionHandler(_:)"
path: /documentation/mapkit/mklookaroundscenerequest/getscenewithcompletionhandler(_:)
url: https://developer.apple.com/documentation/mapkit/mklookaroundscenerequest/getscenewithcompletionhandler(_:)
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# getSceneWithCompletionHandler(_:)

*Instance Method*

Requests a LookAround scene and calls the specified completion handler.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func getSceneWithCompletionHandler(_ completionHandler: @escaping @MainActor @Sendable (MKLookAroundScene?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
var scene: MKLookAroundScene? { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `completionHandler`: A completion handler the framework calls when the scene request completes to indicate the success or failure of the request.

## See Also

### Starting and stopping scene requests

- [`cancel()`](cancel().md) — Cancels the pending scene request.
