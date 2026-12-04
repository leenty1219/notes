---
title: "rectForMapRect:"
path: /documentation/mapkit/mkoverlayview/rectformaprect:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/rectformaprect:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# rectForMapRect:

*Instance Method*

Returns the rectangle in the overlay view that corresponds to the specified rectangle on the map.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (CGRect) rectForMapRect:(MKMapRect) mapRect;
```

## Parameters

- `mapRect`: A rectangle on the two-dimensional map projection.

## Return Value

The rectangle specified in the receiver’s coordinate system.

## Discussion

Because the bounds and frame rectangles of an overlay view do not change after the view has been created, you may call this method from multiple threads simultaneously. Therefore, you may call this method safely from your view’s [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) method.

## See Also

### Converting points on the map

- [`pointForMapPoint:`](pointformappoint_~4704c6.md) — Returns the point in the overlay view that corresponds to specified point on the map. *(deprecated)*
- [`mapPointForPoint:`](mappointforpoint_~f1972e.md) — Returns the map point that corresponds to the specified point in the overlay view. *(deprecated)*
- [`mapRectForRect:`](maprectforrect_~757782.md) — Returns the map rectangle that corresponds to the rectangle in the overlay view’s coordinate system. *(deprecated)*
