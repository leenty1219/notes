---
title: "transform"
path: /documentation/quartzcore/calayer/transform
url: https://developer.apple.com/documentation/quartzcore/calayer/transform
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# transform

*Instance Property*

The transform applied to the layer’s contents. Animatable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var transform: CATransform3D { get set }
```

## Discussion

This property is set to the identity transform by default. Any transformations you apply to the layer occur relative to the layer’s anchor point.

## See Also

### Managing the layer’s transform

- [`sublayerTransform`](sublayertransform.md) — Specifies the transform to apply to sublayers when rendering. Animatable.
- [`affineTransform()`](affinetransform().md) — Returns an affine version of the layer’s transform.
- [`setAffineTransform(_:)`](setaffinetransform(__)~2c1a4d.md) — Sets the layer’s transform to the specified affine transform.
