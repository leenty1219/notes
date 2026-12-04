---
title: "strokeEnd"
path: /documentation/quartzcore/cashapelayer/strokeend
url: https://developer.apple.com/documentation/quartzcore/cashapelayer/strokeend
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# strokeEnd

*Instance Property*

The relative location at which to stop stroking the path. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var strokeEnd: CGFloat { get set }
```

## Discussion

The value of this property must be in the range 0.0 to 1.0. The default value of this property is 1.0.

Combined with the [`strokeStart`](strokestart.md) property, this property defines the subregion of the path to stroke. The value in this property indicates the relative point along the path at which to finish stroking while the [`strokeStart`](strokestart.md) property defines the starting point. A value of 0.0 represents the beginning of the path while a value of 1.0 represents the end of the path. Values in between are interpreted linearly along the path length.

## See Also

### Accessing Shape Style Properties

- [`fillColor`](fillcolor.md) — The color used to fill the shape’s path. Animatable.
- [`fillRule`](fillrule.md) — The fill rule used when filling the shape’s path.
- [`lineCap`](linecap.md) — Specifies the line cap style for the shape’s path.
- [`lineDashPattern`](linedashpattern.md) — The dash pattern applied to the shape’s path when stroked.
- [`lineDashPhase`](linedashphase.md) — The dash phase applied to the shape’s path when stroked. Animatable.
- [`lineJoin`](linejoin.md) — Specifies the line join style for the shape’s path.
- [`lineWidth`](linewidth.md) — Specifies the line width of the shape’s path. Animatable.
- [`miterLimit`](miterlimit.md) — The miter limit used when stroking the shape’s path. Animatable.
- [`strokeColor`](strokecolor.md) — The color used to stroke the shape’s path. Animatable.
- [`strokeStart`](strokestart.md) — The relative location at which to begin stroking the path. Animatable.
