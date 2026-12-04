---
title: "fill(_:with:style:)"
path: /documentation/swiftui/graphicscontext/fill(_:with:style:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/fill(_:with:style:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# fill(_:with:style:)

*Instance Method*

Draws a path into the context and fills the outlined region.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func fill(_ path: Path, with shading: GraphicsContext.Shading, style: FillStyle = FillStyle())
```

## Parameters

- `path`: The outline of the region to fill.
- `shading`: The color or pattern to use when filling the region bounded by `path`.
- `style`: A style that indicates how to rasterize the path.

## Discussion

The current drawing state of the context defines the full drawing operation. For example, the current transformation and clip shapes, and any styles applied to the result, affect the final result.

## See Also

### Drawing a path

- [`stroke(_:with:lineWidth:)`](stroke(__with_linewidth_)~243822.md) — Draws a path into the context with a specified line width.
- [`stroke(_:with:style:)`](stroke(__with_style_)~8e494c.md) — Draws a path into the context with a specified stroke style.
- [`GraphicsContext.Shading`](shading.md) — A color or pattern that you can use to outline or fill a path.
- [`GraphicsContext.GradientOptions`](gradientoptions.md) — Options that affect the rendering of color gradients.
