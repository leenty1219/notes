---
title: "loadingThrottled"
path: /documentation/mapkit/mkerror/loadingthrottled
url: https://developer.apple.com/documentation/mapkit/mkerror/loadingthrottled
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# loadingThrottled

*Type Property*

The data didn’t load because data throttling is in effect.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
static var loadingThrottled: MKError.Code { get }
```

## Discussion

This error can occur if an app makes frequent requests for data over a short period of time.

## See Also

### Error codes

- [`decodingFailed`](decodingfailed.md) — GeoJSON decoding failed.
- [`directionsNotFound`](directionsnotfound.md) — Directions to the specified location aren’t available.
- [`placemarkNotFound`](placemarknotfound.md) — The framework couldn’t find the specified placemark.
- [`serverFailure`](serverfailure.md) — The map server was unable to return the desired information.
- [`unknown`](unknown.md) — An unknown error occurred.
- [`MKError.Code`](code.md) — Error constants for the MapKit framework.
