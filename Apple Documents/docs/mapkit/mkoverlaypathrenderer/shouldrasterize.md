---
title: "shouldRasterize"
path: /documentation/mapkit/mkoverlaypathrenderer/shouldrasterize
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/shouldrasterize
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# shouldRasterize

*Instance Property*

A Boolean value that determines whether the overlay path renderer renders the overlay as a bitmap before compositing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
var shouldRasterize: Bool { get set }
```

## Discussion

The default value is `false`.

Whenever possible, MapKit vectorizes overlay shapes by default so that they scale along with the map and remain sharp. In some cases, you may want to force the rasterization of an overlay and not vectorize it. Set this variable to `true` to force the overlay path renderer to render the overlay as a bitmap.

## See Also

### Drawing the path

- [`applyStrokeProperties(to:atZoomScale:)`](applystrokeproperties(to_atzoomscale_)~d90871.md) — Applies the renderer’s stroke-related drawing properties to the specified graphics context.
- [`applyFillProperties(to:atZoomScale:)`](applyfillproperties(to_atzoomscale_)~ecf5e5.md) — Applies the receiver’s fill-related drawing properties to the specified graphics context.
- [`strokePath(_:in:)`](strokepath(__in_)~f15f3a.md) — Draws a line along the specified path.
- [`fillPath(_:in:)`](fillpath(__in_)~d91adb.md) — Fills the area that the specified path encloses.
