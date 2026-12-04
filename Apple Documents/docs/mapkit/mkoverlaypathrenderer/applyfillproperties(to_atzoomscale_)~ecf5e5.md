---
title: "applyFillProperties(to:atZoomScale:)"
path: /documentation/mapkit/mkoverlaypathrenderer/applyfillproperties(to:atzoomscale:)
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/applyfillproperties(to:atzoomscale:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# applyFillProperties(to:atZoomScale:)

*Instance Method*

Applies the receiver’s fill-related drawing properties to the specified graphics context.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func applyFillProperties(to context: CGContext, atZoomScale zoomScale: MKZoomScale)
```

## Parameters

- `context`: The graphics context used to draw the view’s contents.
- `zoomScale`: The current zoom scale used for drawing.

## Discussion

This is a convenience method for applying all of the drawing properties used when filling a path. This method applies the current fill color to the specified graphics context.

## See Also

### Drawing the path

- [`applyStrokeProperties(to:atZoomScale:)`](applystrokeproperties(to_atzoomscale_)~d90871.md) — Applies the renderer’s stroke-related drawing properties to the specified graphics context.
- [`strokePath(_:in:)`](strokepath(__in_)~f15f3a.md) — Draws a line along the specified path.
- [`fillPath(_:in:)`](fillpath(__in_)~d91adb.md) — Fills the area that the specified path encloses.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean value that determines whether the overlay path renderer renders the overlay as a bitmap before compositing.
