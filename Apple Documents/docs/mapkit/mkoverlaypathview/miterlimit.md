---
title: "miterLimit"
path: /documentation/mapkit/mkoverlaypathview/miterlimit
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/miterlimit
kind: property
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# miterLimit

*Instance Property*

The limiting value that helps avoid spikes at junctions between connected line segments.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property CGFloat miterLimit;
```

## Discussion

The miter limit helps you avoid spikes in paths that use the [`CGLineJoin.miter`](../../coregraphics/cglinejoin/miter.md) join style. If the ratio of the miter length—that is, the diagonal length of the miter join—to the line thickness exceeds the miter limit, the joint is converted to a bevel join. The default miter limit is 10, which results in the conversion of miters whose angle at the joint is less than 11 degrees.

## See Also

### Accessing the drawing attributes

- [`fillColor`](fillcolor.md) — The fill color to use for the path. *(deprecated)*
- [`strokeColor`](strokecolor.md) — The stroke color to use for the path. *(deprecated)*
- [`lineWidth`](linewidth.md) — The stroke width to use for the path. *(deprecated)*
- [`lineJoin`](linejoin.md) — The line join style to apply to corners of the path. *(deprecated)*
- [`lineCap`](linecap.md) — The line cap style to apply to the open ends of the path. *(deprecated)*
- [`lineDashPhase`](linedashphase.md) — The offset (in points) at which to start drawing the dash pattern. *(deprecated)*
- [`lineDashPattern`](linedashpattern.md) — An array of numbers indicating the dash pattern for paths. *(deprecated)*
