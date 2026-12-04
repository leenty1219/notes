---
title: "cubeDimension"
path: /documentation/coreimage/cicolorcubewithcolorspace/cubedimension
url: https://developer.apple.com/documentation/coreimage/cicolorcubewithcolorspace/cubedimension
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# cubeDimension

*Instance Property*

The length, in texels, of each side of the cube texture.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var cubeDimension: Float { get set }
```

## See Also

### Instance Properties

- [`colorSpace`](colorspace.md) — The working color space.
- [`cubeData`](cubedata.md) — The cube texture data to use as a color lookup table.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`extrapolate`](extrapolate.md) — If true, then the filter extrapolates the color cube for any RGB component values outside the range 0.0 to 1.0.
