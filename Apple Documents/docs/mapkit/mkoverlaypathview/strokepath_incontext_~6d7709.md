---
title: "strokePath:inContext:"
path: /documentation/mapkit/mkoverlaypathview/strokepath:incontext:
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/strokepath:incontext:
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# strokePath:inContext:

*Instance Method*

Draws a line along the specified path.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) strokePath:(CGPathRef) path inContext:(CGContextRef) context;
```

## Parameters

- `path`: The path to draw.
- `context`: The graphics context in which to draw the path.

## Discussion

You must set the current stroke color before calling this method. Typically you do this by calling the [`applyStrokePropertiesToContext:atZoomScale:`](applystrokepropertiestocontext_atzoomscale_~6cd30b.md) method prior to drawing. If the [`strokeColor`](strokecolor.md) property is currently `nil`, this method does nothing.

## See Also

### Drawing the Path

- [`applyStrokePropertiesToContext:atZoomScale:`](applystrokepropertiestocontext_atzoomscale_~6cd30b.md) — Applies the receiver’s current stroke-related drawing properties to the specified graphics context. *(deprecated)*
- [`applyFillPropertiesToContext:atZoomScale:`](applyfillpropertiestocontext_atzoomscale_~baa636.md) — Applies the receiver’s current fill-related drawing properties to the specified graphics context *(deprecated)*
- [`fillPath:inContext:`](fillpath_incontext_~649640.md) — Fills the area enclosed by the specified path. *(deprecated)*
