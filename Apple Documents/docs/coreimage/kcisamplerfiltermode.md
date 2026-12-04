---
title: "kCISamplerFilterMode"
path: /documentation/coreimage/kcisamplerfiltermode
url: https://developer.apple.com/documentation/coreimage/kcisamplerfiltermode
kind: var
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# kCISamplerFilterMode

*Global Variable*

The key for the filtering to use when sampling the image. Possible values are [`kCISamplerFilterNearest`](kcisamplerfilternearest.md) and [`kCISamplerFilterLinear`](kcisamplerfilterlinear.md).

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
let kCISamplerFilterMode: String
```

## See Also

### Constants

- [`kCISamplerAffineMatrix`](kcisampleraffinematrix.md) — The key for an affine matrix. The associated value is an `NSArray` object ([*a b c d tx ty*]) that defines the transformation to apply to the sampler.
- [`kCISamplerWrapMode`](kcisamplerwrapmode.md) — The key for the sampler wrap mode. The wrap mode specifies how Core Image produces pixels that are outside the extent of the sample. Possible values are [`kCISamplerWrapBlack`](kcisamplerwrapblack.md) and [`kCISamplerWrapClamp`](kcisampl...
- [`kCISamplerColorSpace`](kcisamplercolorspace.md) — The key for the color space to use when sampling the image.
