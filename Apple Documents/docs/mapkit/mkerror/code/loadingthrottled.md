---
title: "MKError.Code.loadingThrottled"
path: /documentation/mapkit/mkerror/code/loadingthrottled
url: https://developer.apple.com/documentation/mapkit/mkerror/code/loadingthrottled
kind: case
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKError.Code.loadingThrottled

*Case*

The data didn’t load because data throttling is in effect.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
case loadingThrottled
```

## Discussion

This error can occur if an app makes frequent requests for data over a short period of time.

## See Also

### Constants

- [`MKError.Code.decodingFailed`](decodingfailed.md) — GeoJSON decoding failed.
- [`MKError.Code.directionsNotFound`](directionsnotfound.md) — The framework couldn’t find the specified directions.
- [`MKError.Code.placemarkNotFound`](placemarknotfound.md) — The specified placemark could not be found.
- [`MKError.Code.serverFailure`](serverfailure.md) — The map server was unable to return the desired information.
- [`MKError.Code.unknown`](unknown.md) — An unknown error occurred.
