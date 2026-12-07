---
title: "getMapItem(completionHandler:)"
path: /documentation/mapkit/mkmapitemrequest/getmapitem(completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkmapitemrequest/getmapitem(completionhandler:)
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# getMapItem(completionHandler:)

*Instance Method*

Requests a map item and calls the provided completion handler.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func getMapItem(completionHandler: @escaping @MainActor @Sendable (MKMapItem?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
var mapItem: MKMapItem { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: A completion handler the framework calls to indicate the success or failure of the map item request.

## See Also

### Starting and stopping requests

- [`cancel()`](cancel().md) — Cancels an in-progress map item request.
