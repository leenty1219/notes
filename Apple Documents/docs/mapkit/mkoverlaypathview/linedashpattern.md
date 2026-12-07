---
title: "lineDashPattern"
path: /documentation/mapkit/mkoverlaypathview/linedashpattern
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/linedashpattern
kind: property
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# lineDashPattern

*Instance Property*

An array of numbers indicating the dash pattern for paths.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property (copy) NSArray * lineDashPattern;
```

## Discussion

The array contains one or more [`NSNumber`](../../foundation/nsnumber.md) objects that indicate the lengths (measured in points) of the line segments and gaps in the pattern. The values in the array alternate, starting with the first line segment length, followed by the first gap length, followed by the second line segment length, and so on.

This property is set to `nil` by default, which indicates no line dash pattern.

## See Also

### Accessing the drawing attributes

- [`fillColor`](fillcolor.md) — The fill color to use for the path. *(deprecated)*
- [`strokeColor`](strokecolor.md) — The stroke color to use for the path. *(deprecated)*
- [`lineWidth`](linewidth.md) — The stroke width to use for the path. *(deprecated)*
- [`lineJoin`](linejoin.md) — The line join style to apply to corners of the path. *(deprecated)*
- [`lineCap`](linecap.md) — The line cap style to apply to the open ends of the path. *(deprecated)*
- [`miterLimit`](miterlimit.md) — The limiting value that helps avoid spikes at junctions between connected line segments. *(deprecated)*
- [`lineDashPhase`](linedashphase.md) — The offset (in points) at which to start drawing the dash pattern. *(deprecated)*
