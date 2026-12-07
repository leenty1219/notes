---
title: "mapRectForRect:"
path: /documentation/mapkit/mkoverlayview/maprectforrect:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/maprectforrect:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# mapRectForRect:

*Instance Method*

Returns the map rectangle that corresponds to the rectangle in the overlay view’s coordinate system.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (MKMapRect) mapRectForRect:(CGRect) rect;
```

## Parameters

- `rect`: The rectangle specified in the receiver’s coordinate system.

## Return Value

The rectangle on the two-dimensional map project that corresponds to the specified view rectangle.

## Discussion

Because the bounds and frame rectangles of an overlay view do not change after the view has been created, you may call this method from multiple threads simultaneously. Therefore, you may call this method safely from your view’s [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) method.

## See Also

### Converting points on the map

- [`pointForMapPoint:`](pointformappoint_~4704c6.md) — Returns the point in the overlay view that corresponds to specified point on the map. *(deprecated)*
- [`mapPointForPoint:`](mappointforpoint_~f1972e.md) — Returns the map point that corresponds to the specified point in the overlay view. *(deprecated)*
- [`rectForMapRect:`](rectformaprect_~301889.md) — Returns the rectangle in the overlay view that corresponds to the specified rectangle on the map. *(deprecated)*
