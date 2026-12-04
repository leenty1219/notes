---
title: "affineTransform()"
path: /documentation/quartzcore/calayer/affinetransform()
url: https://developer.apple.com/documentation/quartzcore/calayer/affinetransform()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# affineTransform()

*Instance Method*

Returns an affine version of the layer’s transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func affineTransform() -> CGAffineTransform
```

## Return Value

The affine transform structure that corresponds to the value in the layer’s [`transform`](transform.md) property.

## See Also

### Managing the layer’s transform

- [`transform`](transform.md) — The transform applied to the layer’s contents. Animatable.
- [`sublayerTransform`](sublayertransform.md) — Specifies the transform to apply to sublayers when rendering. Animatable.
- [`setAffineTransform(_:)`](setaffinetransform(__)~2c1a4d.md) — Sets the layer’s transform to the specified affine transform.
