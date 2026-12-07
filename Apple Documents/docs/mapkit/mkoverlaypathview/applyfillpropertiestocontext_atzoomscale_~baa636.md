---
title: "applyFillPropertiesToContext:atZoomScale:"
path: /documentation/mapkit/mkoverlaypathview/applyfillpropertiestocontext:atzoomscale:
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/applyfillpropertiestocontext:atzoomscale:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# applyFillPropertiesToContext:atZoomScale:

*Instance Method*

Applies the receiver’s current fill-related drawing properties to the specified graphics context

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) applyFillPropertiesToContext:(CGContextRef) context atZoomScale:(MKZoomScale) zoomScale;
```

## Parameters

- `context`: The graphics context used to draw the view’s contents.
- `zoomScale`: The current zoom scale used for drawing.

## Discussion

This is a convenience method for applying all of the drawing properties used when filling a path. This method applies the current fill color to the specified graphics context.

## See Also

### Drawing the Path

- [`applyStrokePropertiesToContext:atZoomScale:`](applystrokepropertiestocontext_atzoomscale_~6cd30b.md) — Applies the receiver’s current stroke-related drawing properties to the specified graphics context. *(deprecated)*
- [`strokePath:inContext:`](strokepath_incontext_~6d7709.md) — Draws a line along the specified path. *(deprecated)*
- [`fillPath:inContext:`](fillpath_incontext_~649640.md) — Fills the area enclosed by the specified path. *(deprecated)*
