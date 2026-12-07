---
title: "decodingFailed"
path: /documentation/mapkit/mkerror/decodingfailed
url: https://developer.apple.com/documentation/mapkit/mkerror/decodingfailed
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# decodingFailed

*Type Property*

GeoJSON decoding failed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var decodingFailed: MKError.Code { get }
```

## See Also

### Error codes

- [`directionsNotFound`](directionsnotfound.md) — Directions to the specified location aren’t available.
- [`loadingThrottled`](loadingthrottled.md) — The data didn’t load because data throttling is in effect.
- [`placemarkNotFound`](placemarknotfound.md) — The framework couldn’t find the specified placemark.
- [`serverFailure`](serverfailure.md) — The map server was unable to return the desired information.
- [`unknown`](unknown.md) — An unknown error occurred.
- [`MKError.Code`](code.md) — Error constants for the MapKit framework.
