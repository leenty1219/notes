---
title: "setNeedsDisplayInMapRect:zoomScale:"
path: /documentation/mapkit/mkoverlayview/setneedsdisplayinmaprect:zoomscale:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/setneedsdisplayinmaprect:zoomscale:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# setNeedsDisplayInMapRect:zoomScale:

*Instance Method*

Invalidates the view in the given map rectangle but only at the specified zoom scale.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) setNeedsDisplayInMapRect:(MKMapRect) mapRect zoomScale:(MKZoomScale) zoomScale;
```

## Parameters

- `mapRect`: The portion of the overlay that needs to be updated. This value is specified using a map rectangle and not view coordinates. You can convert from a view rectangle to a map rectangle using the [`mapRectForRect:`](maprectforrect_~757782.md) method.
- `zoomScale`: The zoom scale for which you want to invalidate the overlay.

## Discussion

Marking a rectangle as invalid causes that portion of the view to be redrawn during the next update cycle. This method invalidates the overlay only when it is drawn at the specified zoom scale.

## See Also

### Drawing the overlay

- [`canDrawMapRect:zoomScale:`](candrawmaprect_zoomscale_~61c565.md) — Returns a Boolean value indicating whether the overlay view is ready to draw its content. *(deprecated)*
- [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) — Draws the contents of the overlay view. *(deprecated)*
- [`setNeedsDisplayInMapRect:`](setneedsdisplayinmaprect_~5eace3.md) — Invalidates the view in the given map rectangle at all zoom scales. *(deprecated)*
