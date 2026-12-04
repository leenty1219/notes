---
title: "fillPath:inContext:"
path: /documentation/mapkit/mkoverlaypathview/fillpath:incontext:
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/fillpath:incontext:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# fillPath:inContext:

*Instance Method*

Fills the area enclosed by the specified path.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) fillPath:(CGPathRef) path inContext:(CGContextRef) context;
```

## Parameters

- `path`: The path to fill.
- `context`: The graphics context in which to draw the path.

## Discussion

You must set the current fill color before calling this method. Typically you do this by calling the [`applyFillPropertiesToContext:atZoomScale:`](applyfillpropertiestocontext_atzoomscale_~baa636.md) method prior to drawing. If the [`fillColor`](fillcolor.md) property is currently `nil`, this method does nothing.

## See Also

### Drawing the Path

- [`applyStrokePropertiesToContext:atZoomScale:`](applystrokepropertiestocontext_atzoomscale_~6cd30b.md) — Applies the receiver’s current stroke-related drawing properties to the specified graphics context. *(deprecated)*
- [`applyFillPropertiesToContext:atZoomScale:`](applyfillpropertiestocontext_atzoomscale_~baa636.md) — Applies the receiver’s current fill-related drawing properties to the specified graphics context *(deprecated)*
- [`strokePath:inContext:`](strokepath_incontext_~6d7709.md) — Draws a line along the specified path. *(deprecated)*
