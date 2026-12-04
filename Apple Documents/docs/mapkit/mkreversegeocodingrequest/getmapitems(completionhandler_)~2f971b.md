---
title: "getMapItems(completionHandler:)"
path: /documentation/mapkit/mkreversegeocodingrequest/getmapitems(completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkreversegeocodingrequest/getmapitems(completionhandler:)
kind: method
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# getMapItems(completionHandler:)

*Instance Method*

Returns the map items relevant to the reverse geocoded location.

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

### Getting information about map items and the reverse geocoder’s locale’

- [`preferredLocale`](preferredlocale.md) — A value that indicates the preferred locale for the addresses the request returns, or `nil` if the framework should use the device locale.
