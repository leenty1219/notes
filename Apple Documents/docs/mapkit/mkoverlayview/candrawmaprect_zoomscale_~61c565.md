---
title: "canDrawMapRect:zoomScale:"
path: /documentation/mapkit/mkoverlayview/candrawmaprect:zoomscale:
url: https://developer.apple.com/documentation/mapkit/mkoverlayview/candrawmaprect:zoomscale:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# canDrawMapRect:zoomScale:

*Instance Method*

Returns a Boolean value indicating whether the overlay view is ready to draw its content.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (BOOL) canDrawMapRect:(MKMapRect) mapRect zoomScale:(MKZoomScale) zoomScale;
```

## Parameters

- `mapRect`: The map rectangle that needs to be updated.
- `zoomScale`: The current scale factor applied to the map.

## Return Value

[`true`](../../swift/true.md) if this view is ready to draw its contents or [`false`](../../swift/false.md) if it is not.

## Discussion

Overlay views can override this method in situations where they may depend on the availability of other information to draw their contents. For example, an overlay view showing traffic information might want to delay drawing until it has all of the traffic data it needs. In such a case, it can return [`false`](../../swift/false.md) from this method to indicate that it is not ready.

If you return [`false`](../../swift/false.md) from this method, your application is responsible for calling the [`setNeedsDisplayInMapRect:zoomScale:`](setneedsdisplayinmaprect_zoomscale_~98114a.md) method when the overlay view subsequently becomes ready to draw its contents.

The default implementation of this method returns [`true`](../../swift/true.md).

## See Also

### Drawing the overlay

- [`drawMapRect:zoomScale:inContext:`](drawmaprect_zoomscale_incontext_~e05266.md) — Draws the contents of the overlay view. *(deprecated)*
- [`setNeedsDisplayInMapRect:`](setneedsdisplayinmaprect_~5eace3.md) — Invalidates the view in the given map rectangle at all zoom scales. *(deprecated)*
- [`setNeedsDisplayInMapRect:zoomScale:`](setneedsdisplayinmaprect_zoomscale_~98114a.md) — Invalidates the view in the given map rectangle but only at the specified zoom scale. *(deprecated)*
