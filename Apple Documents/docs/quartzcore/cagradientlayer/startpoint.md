---
title: "startPoint"
path: /documentation/quartzcore/cagradientlayer/startpoint
url: https://developer.apple.com/documentation/quartzcore/cagradientlayer/startpoint
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# startPoint

*Instance Property*

The start point of the gradient when drawn in the layer’s coordinate space. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var startPoint: CGPoint { get set }
```

## Discussion

The start point corresponds to the first stop of the gradient. The point is defined in the unit coordinate space and is then mapped to the layer’s bounds rectangle when drawn.

Default value is `(0.5,0.0)`.

## See Also

### Gradient Style Properties

- [`colors`](colors.md) — An array of `CGColorRef` objects defining the color of each gradient stop. Animatable.
- [`locations`](locations.md) — An optional array of NSNumber objects defining the location of each gradient stop. Animatable.
- [`endPoint`](endpoint.md) — The end point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`type`](type.md) — Style of gradient drawn by the layer.
