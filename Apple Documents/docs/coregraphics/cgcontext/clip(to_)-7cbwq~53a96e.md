---
title: "clip(to:)"
path: /documentation/coregraphics/cgcontext/clip(to:)-7cbwq
url: https://developer.apple.com/documentation/coregraphics/cgcontext/clip(to:)-7cbwq
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# clip(to:)

*Instance Method*

Sets the clipping path to the intersection of the current clipping path with the area defined by the specified rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func clip(to rect: CGRect)
```

## Parameters

- `rect`: The location and dimensions of the rectangle, in user space, to be used in determining the new clipping path.

## Discussion

This function sets the specified graphics context’s clipping region to the area which intersects both the current clipping path and the specified rectangle.

After determining the new clipping path, the function resets the context’s current path to an empty path.

## See Also

### Working with the Current Clipping Path

- [`clip(using:)`](clip(using_)~38d95c.md) — Modifies the current clipping path.
- [`clip(to:)`](clip(to_)-2eg0~645da6.md) — Sets the clipping path to the intersection of the current clipping path with the region defined by an array of rectangles.
- [`clip(to:mask:)`](clip(to_mask_)~d98eb3.md) — Maps a mask into the specified rectangle and intersects it with the current clipping area of the graphics context.
- [`boundingBoxOfClipPath`](boundingboxofclippath.md) — Returns the bounding box of a clipping path.
