---
title: "lineCap"
path: /documentation/mapkit/mkoverlaypathview/linecap
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/linecap
kind: property
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# lineCap

*Instance Property*

The line cap style to apply to the open ends of the path.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property CGLineCap lineCap;
```

## Discussion

The line cap style is applied to the start and end points of any open subpaths. This property does not affect closed subpaths. The default line cap style is [`CGLineCap.butt`](../../coregraphics/cglinecap/butt.md).

## See Also

### Accessing the drawing attributes

- [`fillColor`](fillcolor.md) — The fill color to use for the path. *(deprecated)*
- [`strokeColor`](strokecolor.md) — The stroke color to use for the path. *(deprecated)*
- [`lineWidth`](linewidth.md) — The stroke width to use for the path. *(deprecated)*
- [`lineJoin`](linejoin.md) — The line join style to apply to corners of the path. *(deprecated)*
- [`miterLimit`](miterlimit.md) — The limiting value that helps avoid spikes at junctions between connected line segments. *(deprecated)*
- [`lineDashPhase`](linedashphase.md) — The offset (in points) at which to start drawing the dash pattern. *(deprecated)*
- [`lineDashPattern`](linedashpattern.md) — An array of numbers indicating the dash pattern for paths. *(deprecated)*
