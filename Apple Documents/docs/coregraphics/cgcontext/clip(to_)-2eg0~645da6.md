---
title: "clip(to:)"
path: /documentation/coregraphics/cgcontext/clip(to:)-2eg0
url: https://developer.apple.com/documentation/coregraphics/cgcontext/clip(to:)-2eg0
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# clip(to:)

*Instance Method*

Sets the clipping path to the intersection of the current clipping path with the region defined by an array of rectangles.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func clip(to rects: [CGRect])
```

## Parameters

- `rects`: An array of rectangles, in user space coordinates.

## Discussion

This method sets the clipping path to the intersection of the current clipping path and the region within the specified rectangles.

After determining the new clipping path, the function resets the context’s current path to an empty path.

## See Also

### Working with the Current Clipping Path

- [`clip(using:)`](clip(using_)~38d95c.md) — Modifies the current clipping path.
- [`clip(to:)`](clip(to_)-7cbwq~53a96e.md) — Sets the clipping path to the intersection of the current clipping path with the area defined by the specified rectangle.
- [`clip(to:mask:)`](clip(to_mask_)~d98eb3.md) — Maps a mask into the specified rectangle and intersects it with the current clipping area of the graphics context.
- [`boundingBoxOfClipPath`](boundingboxofclippath.md) — Returns the bounding box of a clipping path.
