---
title: "getMapItems(completionHandler:)"
path: /documentation/mapkit/mkgeocodingrequest/getmapitems(completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkgeocodingrequest/getmapitems(completionhandler:)
kind: method
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# getMapItems(completionHandler:)

*Instance Method*

Returns the map items relevant to the geocoded location.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func getMapItems(completionHandler: @escaping @MainActor @Sendable ([MKMapItem]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
var mapItems: [MKMapItem] { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## See Also

### Getting information about the geocoder

- [`addressString`](addressstring.md) — The string used to initialize the geocoder.
- [`preferredLocale`](preferredlocale.md) — A value that indicates the default locale the geocoder should use when processing requests.
- [`region`](region.md) — The geographic region for the framework to use as the bounds for the request; defaults to a region that covers the whole world.
