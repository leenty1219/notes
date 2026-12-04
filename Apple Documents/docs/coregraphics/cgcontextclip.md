---
title: "CGContextClip"
path: /documentation/coregraphics/cgcontextclip
url: https://developer.apple.com/documentation/coregraphics/cgcontextclip
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextClip

*Function*

Modifies the current clipping path, using the nonzero winding number rule.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextClip(CGContextRef c);
```

## Parameters

- `c`: A graphics context that contains a path. If the context does not have a current path, the function does nothing.

## Discussion

The function uses the nonzero winding number rule to calculate the intersection of the current path with the current clipping path. The path resulting from the intersection is used as the new current clipping path for subsequent painting operations.

If the current path includes any open subpaths, the paths are treated as if they were closed by calling [`closePath()`](cgcontext/closepath().md).

Unlike the current path, the current clipping path is part of the graphics state. Therefore, to re-enlarge the paintable area by restoring the clipping path to a prior state, you must save the graphics state before you clip and restore the graphics state after you’ve completed any clipped drawing.

After determining the new clipping path, the function resets the context’s current path to an empty path.

## See Also

### Working with the Current Clipping Path

- [`clip(to:)`](cgcontext/clip(to_)-7cbwq~53a96e.md) — Sets the clipping path to the intersection of the current clipping path with the area defined by the specified rectangle.
- [`clip(to:mask:)`](cgcontext/clip(to_mask_)~d98eb3.md) — Maps a mask into the specified rectangle and intersects it with the current clipping area of the graphics context.
- [`boundingBoxOfClipPath`](cgcontext/boundingboxofclippath.md) — Returns the bounding box of a clipping path.
- [`CGContextEOClip`](cgcontexteoclip.md) — Modifies the current clipping path, using the even-odd rule.
- [`CGContextClipToRects`](cgcontextcliptorects.md) — Sets the clipping path to the intersection of the current clipping path with the region defined by an array of rectangles.
