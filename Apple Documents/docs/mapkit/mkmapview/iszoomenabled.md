---
title: "isZoomEnabled"
path: /documentation/mapkit/mkmapview/iszoomenabled
url: https://developer.apple.com/documentation/mapkit/mkmapview/iszoomenabled
kind: property
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# isZoomEnabled

*Instance Property*

A Boolean value that determines whether the user may use pinch gestures to zoom in and out of the map.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var isZoomEnabled: Bool { get set }
```

## Discussion

This property controls only user interactions with the map. If you set the value of this property to [`false`](../../swift/false.md), you may still change the zoom level programmatically by changing the value in the [`region`](region.md) property.

The default value of this property is [`true`](../../swift/true.md).

## See Also

### Accessing map properties

- [`MKMapType`](../mkmaptype.md) — The type of map to display. *(deprecated)*
- [`isScrollEnabled`](isscrollenabled.md) — A Boolean value that determines whether the user may scroll around the map.
- [`isPitchEnabled`](ispitchenabled.md) — A Boolean value that indicates whether the map uses the camera’s pitch information.
- [`isRotateEnabled`](isrotateenabled.md) — A Boolean value that indicates whether the map uses the camera’s heading information.
- [`mapType`](maptype.md) — The type of data the map view displays. *(deprecated)*
