---
title: "colorSpace"
path: /documentation/coreimage/cicolorcubewithcolorspace/colorspace
url: https://developer.apple.com/documentation/coreimage/cicolorcubewithcolorspace/colorspace
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# colorSpace

*Instance Property*

The working color space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var colorSpace: CGColorSpace? { get set }
```

## See Also

### Instance Properties

- [`cubeData`](cubedata.md) — The cube texture data to use as a color lookup table.
- [`cubeDimension`](cubedimension.md) — The length, in texels, of each side of the cube texture.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`extrapolate`](extrapolate.md) — If true, then the filter extrapolates the color cube for any RGB component values outside the range 0.0 to 1.0.
