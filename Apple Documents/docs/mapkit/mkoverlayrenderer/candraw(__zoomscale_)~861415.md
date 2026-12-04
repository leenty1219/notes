---
title: "canDraw(_:zoomScale:)"
path: /documentation/mapkit/mkoverlayrenderer/candraw(_:zoomscale:)
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer/candraw(_:zoomscale:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# canDraw(_:zoomScale:)

*Instance Method*

Returns a Boolean value that indicates whether the overlay view is ready to draw its content.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func canDraw(_ mapRect: MKMapRect, zoomScale: MKZoomScale) -> Bool
```

## Parameters

- `mapRect`: The map rectangle that the renderer needs to update.
- `zoomScale`: The current scale factor applied to the map.

## Return Value

[`true`](../../swift/true.md) if this overlay renderer is ready to draw its contents on the map or [`false`](../../swift/false.md) if it is not.

## Discussion

Overlay renderers can override this method in situations where they may depend on the availability of other information to draw their contents. For example, a renderer showing traffic information might want to delay drawing until it has all of the traffic data it needs. In such a case, it can return [`false`](../../swift/false.md) from this method to indicate that it’s not ready. An overlay renderer might also return [`false`](../../swift/false.md) if it doesn’t draw content in the specified rectangle.

If you return [`false`](../../swift/false.md) from this method, your application is responsible for calling the [`setNeedsDisplay(_:zoomScale:)`](setneedsdisplay(__zoomscale_)~800bd2.md) method when the overlay renderer subsequently becomes ready to draw its contents.

The default implementation of this method returns [`true`](../../swift/true.md).

## See Also

### Drawing the overlay

- [`draw(_:zoomScale:in:)`](draw(__zoomscale_in_)~d71d8b.md) — Draws the overlay’s contents at the specified location on the map.
- [`setNeedsDisplay()`](setneedsdisplay().md) — Invalidates the entire contents of the overlay for all zoom scales.
- [`setNeedsDisplay(_:)`](setneedsdisplay(__)~e38427.md) — Invalidates the specified portion of the overlay at all zoom scales.
- [`setNeedsDisplay(_:zoomScale:)`](setneedsdisplay(__zoomscale_)~800bd2.md) — Invalidates the specified portion of the overlay, but only at the specified zoom scale.
