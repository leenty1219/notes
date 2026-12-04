---
title: "position"
path: /documentation/quartzcore/calayer/position
url: https://developer.apple.com/documentation/quartzcore/calayer/position
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# position

*Instance Property*

The layer’s position in its superlayer’s coordinate space. Animatable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var position: CGPoint { get set }
```

## Discussion

The value of this property is specified in points and is always specified relative to the value in the [`anchorPoint`](anchorpoint.md) property. For new standalone layers, the default position is set to (0.0, 0.0). Changing the [`frame`](frame.md) property also updates the value in this property.

For more information about the relationship between the [`frame`](frame.md), [`bounds`](bounds.md), [`anchorPoint`](anchorpoint.md) and [`position`](position.md) properties, see [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514).

## See Also

### Modifying the layer geometry

- [`frame`](frame.md) — The layer’s frame rectangle.
- [`bounds`](bounds.md) — The layer’s bounds rectangle. Animatable.
- [`zPosition`](zposition.md) — The layer’s position on the z axis. Animatable.
- [`anchorPointZ`](anchorpointz.md) — The anchor point for the layer’s position along the z axis. Animatable.
- [`anchorPoint`](anchorpoint.md) — Defines the anchor point of the layer’s bounds rectangle. Animatable.
- [`contentsScale`](contentsscale.md) — The scale factor applied to the layer.
