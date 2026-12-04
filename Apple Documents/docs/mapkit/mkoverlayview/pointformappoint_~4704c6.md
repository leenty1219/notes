---
title: "pointForMapPoint:"
path: /documentation/mapkit/mkoverlayview/pointformappoint:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/pointformappoint:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# pointForMapPoint:

*Instance Method*

Returns the point in the overlay view that corresponds to specified point on the map.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (CGPoint) pointForMapPoint:(MKMapPoint) mapPoint;
```

## Parameters

- `mapPoint`: A point on the two-dimensional map projection. If you have a coordinate value (latitude and longitude), you can use the [`init(_:)`](../mkmappoint/init(__)~00a2b9.md) function to convert that coordinate to a map point.

## Return Value

The point in the receiver’s coordinate system that corresponds to the map point.

## Discussion

Because the bounds and frame rectangles of an overlay view do not change after the view has been created, you may call this method from multiple threads simultaneously. Therefore, you may call this method safely from your view’s [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) method.

## See Also

### Converting points on the map

- [`mapPointForPoint:`](mappointforpoint_~f1972e.md) — Returns the map point that corresponds to the specified point in the overlay view. *(deprecated)*
- [`rectForMapRect:`](rectformaprect_~301889.md) — Returns the rectangle in the overlay view that corresponds to the specified rectangle on the map. *(deprecated)*
- [`mapRectForRect:`](maprectforrect_~757782.md) — Returns the map rectangle that corresponds to the rectangle in the overlay view’s coordinate system. *(deprecated)*
