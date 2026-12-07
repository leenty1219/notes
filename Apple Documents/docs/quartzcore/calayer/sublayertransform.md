---
title: "sublayerTransform"
path: /documentation/quartzcore/calayer/sublayertransform
url: https://developer.apple.com/documentation/quartzcore/calayer/sublayertransform
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# sublayerTransform

*Instance Property*

Specifies the transform to apply to sublayers when rendering. Animatable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var sublayerTransform: CATransform3D { get set }
```

## Discussion

You typically use this property to add perspective and other viewing effects to embedded layers. You add perspective by setting the sublayer transform to the desired projection matrix. The default value of this property is the identity transform.

## See Also

### Managing the layer’s transform

- [`transform`](transform.md) — The transform applied to the layer’s contents. Animatable.
- [`affineTransform()`](affinetransform().md) — Returns an affine version of the layer’s transform.
- [`setAffineTransform(_:)`](setaffinetransform(__)~2c1a4d.md) — Sets the layer’s transform to the specified affine transform.
