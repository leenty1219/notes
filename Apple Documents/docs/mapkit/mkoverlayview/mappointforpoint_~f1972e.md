---
title: "mapPointForPoint:"
path: /documentation/mapkit/mkoverlayview/mappointforpoint:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/mappointforpoint:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# mapPointForPoint:

*Instance Method*

Returns the map point that corresponds to the specified point in the overlay view.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (MKMapPoint) mapPointForPoint:(CGPoint) point;
```

## Parameters

- `point`: The point in the view’s coordinate system that you want to convert.

## Return Value

The point on the two-dimensional map projection corresponding to the specified point.

## Discussion

Because the bounds and frame rectangles of an overlay view do not change after the view has been created, you may call this method from multiple threads simultaneously. Therefore, you may call this method safely from your view’s [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) method.

## See Also

### Converting points on the map

- [`pointForMapPoint:`](pointformappoint_~4704c6.md) — Returns the point in the overlay view that corresponds to specified point on the map. *(deprecated)*
- [`rectForMapRect:`](rectformaprect_~301889.md) — Returns the rectangle in the overlay view that corresponds to the specified rectangle on the map. *(deprecated)*
- [`mapRectForRect:`](maprectforrect_~757782.md) — Returns the map rectangle that corresponds to the rectangle in the overlay view’s coordinate system. *(deprecated)*
