---
title: "maskImage"
path: /documentation/coreimage/cicolorcubesmixedwithmask/maskimage
url: https://developer.apple.com/documentation/coreimage/cicolorcubesmixedwithmask/maskimage
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# maskImage

*Instance Property*

A masking image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var maskImage: CIImage? { get set }
```

## See Also

### Instance Properties

- [`colorSpace`](colorspace.md) — The working color space.
- [`cube0Data`](cube0data.md) — The cube texture data to use as a color lookup table.
- [`cube1Data`](cube1data.md) — The cube texture data to use as a color lookup table.
- [`cubeDimension`](cubedimension.md) — The length, in texels, of each side of the cube texture.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`extrapolate`](extrapolate.md) — If true, then the filter extrapolates the color cube for any RGB component values outside the range 0.0 to 1.0.
