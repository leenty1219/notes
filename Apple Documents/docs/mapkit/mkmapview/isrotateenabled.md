---
title: "isRotateEnabled"
path: /documentation/mapkit/mkmapview/isrotateenabled
url: https://developer.apple.com/documentation/mapkit/mkmapview/isrotateenabled
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+"
---

# isRotateEnabled

*Instance Property*

A Boolean value that indicates whether the map uses the camera’s heading information.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+

```swift
var isRotateEnabled: Bool { get set }
```

## Discussion

When this property is [`true`](../../swift/true.md) and the framework associates a valid camera with the map, the map uses the camera’s heading angle to rotate the plane of the map around its center point. When this property is [`false`](../../swift/false.md), the map view ignores the camera’s heading angle and the map orients so that the map view situates true north at the top.

## See Also

### Accessing map properties

- [`MKMapType`](../mkmaptype.md) — The type of map to display. *(deprecated)*
- [`isZoomEnabled`](iszoomenabled.md) — A Boolean value that determines whether the user may use pinch gestures to zoom in and out of the map.
- [`isScrollEnabled`](isscrollenabled.md) — A Boolean value that determines whether the user may scroll around the map.
- [`isPitchEnabled`](ispitchenabled.md) — A Boolean value that indicates whether the map uses the camera’s pitch information.
- [`mapType`](maptype.md) — The type of data the map view displays. *(deprecated)*
