---
title: "inputImage"
path: /documentation/coreimage/cicolorcubewithcolorspace/inputimage
url: https://developer.apple.com/documentation/coreimage/cicolorcubewithcolorspace/inputimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# inputImage

*Instance Property*

The image to use as an input image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var inputImage: CIImage? { get set }
```

## See Also

### Instance Properties

- [`colorSpace`](colorspace.md) — The working color space.
- [`cubeData`](cubedata.md) — The cube texture data to use as a color lookup table.
- [`cubeDimension`](cubedimension.md) — The length, in texels, of each side of the cube texture.
- [`extrapolate`](extrapolate.md) — If true, then the filter extrapolates the color cube for any RGB component values outside the range 0.0 to 1.0.
