---
title: "fillPath(_:in:)"
path: /documentation/mapkit/mkoverlaypathrenderer/fillpath(_:in:)
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/fillpath(_:in:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# fillPath(_:in:)

*Instance Method*

Fills the area that the specified path encloses.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func fillPath(_ path: CGPath, in context: CGContext)
```

## Parameters

- `path`: The path to fill.
- `context`: The graphics context in which to draw the path.

## Discussion

You must set the current fill color before calling this method. Typically you do this by calling the [`applyFillProperties(to:atZoomScale:)`](applyfillproperties(to_atzoomscale_)~ecf5e5.md) method prior to drawing. If the [`fillColor`](fillcolor.md) property is currently `nil`, this method does nothing.

## See Also

### Drawing the path

- [`applyStrokeProperties(to:atZoomScale:)`](applystrokeproperties(to_atzoomscale_)~d90871.md) — Applies the renderer’s stroke-related drawing properties to the specified graphics context.
- [`applyFillProperties(to:atZoomScale:)`](applyfillproperties(to_atzoomscale_)~ecf5e5.md) — Applies the receiver’s fill-related drawing properties to the specified graphics context.
- [`strokePath(_:in:)`](strokepath(__in_)~f15f3a.md) — Draws a line along the specified path.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean value that determines whether the overlay path renderer renders the overlay as a bitmap before compositing.
