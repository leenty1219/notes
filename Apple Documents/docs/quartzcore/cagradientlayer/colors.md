---
title: "colors"
path: /documentation/quartzcore/cagradientlayer/colors
url: https://developer.apple.com/documentation/quartzcore/cagradientlayer/colors
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# colors

*Instance Property*

An array of `CGColorRef` objects defining the color of each gradient stop. Animatable.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var colors: [Any]? { get set }
```

## Discussion

Defaults to `nil`.

## See Also

### Gradient Style Properties

- [`locations`](locations.md) — An optional array of NSNumber objects defining the location of each gradient stop. Animatable.
- [`endPoint`](endpoint.md) — The end point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`startPoint`](startpoint.md) — The start point of the gradient when drawn in the layer’s coordinate space. Animatable.
- [`type`](type.md) — Style of gradient drawn by the layer.
