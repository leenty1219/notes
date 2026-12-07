---
title: "strokePath(_:in:)"
path: /documentation/mapkit/mkoverlaypathrenderer/strokepath(_:in:)
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/strokepath(_:in:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# strokePath(_:in:)

*Instance Method*

Draws a line along the specified path.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func strokePath(_ path: CGPath, in context: CGContext)
```

## Parameters

- `path`: The path to draw.
- `context`: The graphics context in which to draw the path.

## Discussion

You must set the current stroke color before calling this method. Typically you do this by calling the [`applyStrokeProperties(to:atZoomScale:)`](applystrokeproperties(to_atzoomscale_)~d90871.md) method prior to drawing. If the [`strokeColor`](strokecolor.md) property is currently `nil`, this method does nothing.

## See Also

### Drawing the path

- [`applyStrokeProperties(to:atZoomScale:)`](applystrokeproperties(to_atzoomscale_)~d90871.md) — Applies the renderer’s stroke-related drawing properties to the specified graphics context.
- [`applyFillProperties(to:atZoomScale:)`](applyfillproperties(to_atzoomscale_)~ecf5e5.md) — Applies the receiver’s fill-related drawing properties to the specified graphics context.
- [`fillPath(_:in:)`](fillpath(__in_)~d91adb.md) — Fills the area that the specified path encloses.
- [`shouldRasterize`](shouldrasterize.md) — A Boolean value that determines whether the overlay path renderer renders the overlay as a bitmap before compositing.
