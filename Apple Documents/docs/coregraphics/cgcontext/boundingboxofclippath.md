---
title: "boundingBoxOfClipPath"
path: /documentation/coregraphics/cgcontext/boundingboxofclippath
url: https://developer.apple.com/documentation/coregraphics/cgcontext/boundingboxofclippath
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# boundingBoxOfClipPath

*Instance Property*

Returns the bounding box of a clipping path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var boundingBoxOfClipPath: CGRect { get }
```

## Discussion

The bounding box is the smallest rectangle completely enclosing all points in the clipping path, including control points for any Bezier curves in the path.

## See Also

### Working with the Current Clipping Path

- [`clip(using:)`](clip(using_)~38d95c.md) — Modifies the current clipping path.
- [`clip(to:)`](clip(to_)-7cbwq~53a96e.md) — Sets the clipping path to the intersection of the current clipping path with the area defined by the specified rectangle.
- [`clip(to:)`](clip(to_)-2eg0~645da6.md) — Sets the clipping path to the intersection of the current clipping path with the region defined by an array of rectangles.
- [`clip(to:mask:)`](clip(to_mask_)~d98eb3.md) — Maps a mask into the specified rectangle and intersects it with the current clipping area of the graphics context.
