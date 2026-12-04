---
title: "CGContextDrawLayerAtPoint"
path: /documentation/coregraphics/cgcontextdrawlayeratpoint
url: https://developer.apple.com/documentation/coregraphics/cgcontextdrawlayeratpoint
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextDrawLayerAtPoint

*Function*

Draws the contents of a CGLayer object at the specified point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextDrawLayerAtPoint(CGContextRef context, CGPoint point, CGLayerRef layer);
```

## Parameters

- `context`: The graphics context associated with the layer.
- `point`: The location, in current user space coordinates, to use as the origin for the drawing.
- `layer`: The layer whose contents you want to draw.

## Discussion

Calling the function `CGContextDrawLayerAtPoint` is equivalent to calling the function `CGContextDrawLayerInRect` with a rectangle that has its origin at `point` and its size equal to the size of the layer.

## See Also

### Drawing Core Graphics Layers

- [`CGContextDrawLayerInRect`](cgcontextdrawlayerinrect.md) — Draws the contents of a layer object into the specified rectangle.
