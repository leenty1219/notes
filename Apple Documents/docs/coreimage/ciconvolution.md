---
title: "CIConvolution"
path: /documentation/coreimage/ciconvolution
url: https://developer.apple.com/documentation/coreimage/ciconvolution
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIConvolution

*Protocol*

The properties you use to configure a convolution filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIConvolution : CIFilterProtocol
```

## Topics

### Instance Properties

- [`bias`](ciconvolution/bias.md) — A value that’s added to each output pixel.
- [`inputImage`](ciconvolution/inputimage.md) — The image to use as an input image.
- [`weights`](ciconvolution/weights.md) — The convolution kernel.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`convolution3X3()`](cifilter-swift.class/convolution3x3().md) — Applies a convolution 3 x 3 filter to the `RGBA` components of an image.
- [`convolution5X5()`](cifilter-swift.class/convolution5x5().md) — Applies a convolution 5 x 5 filter to the `RGBA` components image.
- [`convolution7X7()`](cifilter-swift.class/convolution7x7().md) — Applies a convolution 7 x 7 filter to the `RGBA` color components of an image.
- [`convolution9Horizontal()`](cifilter-swift.class/convolution9horizontal().md) — Applies a convolution-9 horizontal filter to the `RGBA` components of an image.
- [`convolution9Vertical()`](cifilter-swift.class/convolution9vertical().md) — Applies a convolution-9 vertical filter to the `RGBA` components of an image.
