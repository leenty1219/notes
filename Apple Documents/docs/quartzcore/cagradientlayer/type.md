---
title: "type"
path: /documentation/quartzcore/cagradientlayer/type
url: https://developer.apple.com/documentation/quartzcore/cagradientlayer/type
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# type

*Instance Property*

Style of gradient drawn by the layer.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var type: CAGradientLayerType { get set }
```

## Discussion

Defaults to [`axial`](../cagradientlayertype/axial.md).

## See Also

### Gradient Style Properties

- [`colors`](colors.md) — An array of `CGColorRef` objects defining the color of each gradient stop. Animatable.
- [`locations`](locations.md) — An optional array of NSNumber objects defining the location of each gradient stop. Animatable.
- [`endPoint`](endpoint.md) — The end point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`startPoint`](startpoint.md) — The start point of the gradient when drawn in the layer’s coordinate space. Animatable.
