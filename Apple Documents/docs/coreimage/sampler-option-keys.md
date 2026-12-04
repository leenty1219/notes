---
title: "Sampler Option Keys"
path: /documentation/coreimage/sampler-option-keys
url: https://developer.apple.com/documentation/coreimage/sampler-option-keys
kind: collectionGroup
module: Core Image
---

# Sampler Option Keys

*API Collection*

Keys for creating a sampler.

## Topics

### Constants

- [`kCISamplerAffineMatrix`](kcisampleraffinematrix.md) — The key for an affine matrix. The associated value is an `NSArray` object ([*a b c d tx ty*]) that defines the transformation to apply to the sampler.
- [`kCISamplerWrapMode`](kcisamplerwrapmode.md) — The key for the sampler wrap mode. The wrap mode specifies how Core Image produces pixels that are outside the extent of the sample. Possible values are [`kCISamplerWrapBlack`](kcisamplerwrapblack.md) and [`kCISamplerWrapClamp`](kcisampl...
- [`kCISamplerFilterMode`](kcisamplerfiltermode.md) — The key for the filtering to use when sampling the image. Possible values are [`kCISamplerFilterNearest`](kcisamplerfilternearest.md) and [`kCISamplerFilterLinear`](kcisamplerfilterlinear.md).
- [`kCISamplerColorSpace`](kcisamplercolorspace.md) — The key for the color space to use when sampling the image.

## See Also

### Constants

- [Sampler Option Values](sampler-option-values.md) — Values for sampler option keys.
