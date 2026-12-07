---
title: "applyStrokePropertiesToContext:atZoomScale:"
path: /documentation/mapkit/mkoverlaypathview/applystrokepropertiestocontext:atzoomscale:
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/applystrokepropertiestocontext:atzoomscale:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# applyStrokePropertiesToContext:atZoomScale:

*Instance Method*

Applies the receiver’s current stroke-related drawing properties to the specified graphics context.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) applyStrokePropertiesToContext:(CGContextRef) context atZoomScale:(MKZoomScale) zoomScale;
```

## Parameters

- `context`: The graphics context used to draw the view’s contents.
- `zoomScale`: The current zoom scale used for drawing.

## Discussion

This is a convenience method for applying all of the drawing properties used when stroking a path. This method applies the stroke color, line width, line join, line cap, miter limit, line dash phase, and line dash attributes to the specified graphics context. This method applies the scale factor in the `zoomScale` parameter to the line width and line dash pattern automatically so that lines scale appropriately.

This method does not save the current graphics state before applying the new attributes. You must save it yourself and restore it later when you are done drawing.

## See Also

### Drawing the Path

- [`applyFillPropertiesToContext:atZoomScale:`](applyfillpropertiestocontext_atzoomscale_~baa636.md) — Applies the receiver’s current fill-related drawing properties to the specified graphics context *(deprecated)*
- [`strokePath:inContext:`](strokepath_incontext_~6d7709.md) — Draws a line along the specified path. *(deprecated)*
- [`fillPath:inContext:`](fillpath_incontext_~649640.md) — Fills the area enclosed by the specified path. *(deprecated)*
