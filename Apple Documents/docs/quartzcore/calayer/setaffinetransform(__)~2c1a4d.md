---
title: "setAffineTransform(_:)"
path: /documentation/quartzcore/calayer/setaffinetransform(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/setaffinetransform(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# setAffineTransform(_:)

*Instance Method*

Sets the layer’s transform to the specified affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func setAffineTransform(_ m: CGAffineTransform)
```

## Parameters

- `m`: The affine transform to use for the layer’s transform.

## See Also

### Managing the layer’s transform

- [`transform`](transform.md) — The transform applied to the layer’s contents. Animatable.
- [`sublayerTransform`](sublayertransform.md) — Specifies the transform to apply to sublayers when rendering. Animatable.
- [`affineTransform()`](affinetransform().md) — Returns an affine version of the layer’s transform.
