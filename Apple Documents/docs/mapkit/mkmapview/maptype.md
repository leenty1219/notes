---
title: "mapType"
path: /documentation/mapkit/mkmapview/maptype
url: https://developer.apple.com/documentation/mapkit/mkmapview/maptype
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 27.2), iPadOS 3.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# mapType

*Instance Property*

The type of data the map view displays.

**Availability:** iOS 3.0+ (deprecated 27.2), iPadOS 3.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.9+ (deprecated 27.2), tvOS 9.2+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
var mapType: MKMapType { get set }
```

## Discussion

Changing the value in this property may cause the receiver to begin loading new map content. For example, changing from [`MKMapType.standard`](../mkmaptype/standard.md) to [`MKMapType.satellite`](../mkmaptype/satellite.md) might cause it to begin loading the satellite imagery for the map. If the map needs new data, however, it loads asynchronously and MapKit sends appropriate messages to the receiver’s delegate indicating the status of the operation.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Accessing map properties

- [`MKMapType`](../mkmaptype.md) — The type of map to display. *(deprecated)*
- [`isZoomEnabled`](iszoomenabled.md) — A Boolean value that determines whether the user may use pinch gestures to zoom in and out of the map.
- [`isScrollEnabled`](isscrollenabled.md) — A Boolean value that determines whether the user may scroll around the map.
- [`isPitchEnabled`](ispitchenabled.md) — A Boolean value that indicates whether the map uses the camera’s pitch information.
- [`isRotateEnabled`](isrotateenabled.md) — A Boolean value that indicates whether the map uses the camera’s heading information.
