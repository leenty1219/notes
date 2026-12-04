---
title: "blendKernel"
path: /documentation/coreimage/cirenderdestination/blendkernel
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/blendkernel
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# blendKernel

*Instance Property*

The destination’s blend kernel.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var blendKernel: CIBlendKernel? { get set }
```

## See Also

### Customizing Rendering

- [`alphaMode`](alphamode.md) — The render destination’s representation of alpha (transparency) values.
- [`CIRenderDestinationAlphaMode`](../cirenderdestinationalphamode.md) — Different ways of representing alpha.
- [`blendsInDestinationColorSpace`](blendsindestinationcolorspace.md) — Indicator of whether to blend in the destination’s color space.
- [`colorSpace`](colorspace.md) — The destination’s color space.
- [`width`](width.md) — The render destination’s row width.
- [`height`](height.md) — The render destination’s buffer height.
- [`isClamped`](isclamped.md) — Indicator of whether or not the destination clamps.
- [`isDithered`](isdithered.md) — Indicator of whether or not the destination dithers.
- [`isFlipped`](isflipped.md) — Indicator of whether the destination is flipped.
