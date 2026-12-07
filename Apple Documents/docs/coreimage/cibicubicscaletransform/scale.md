---
title: "scale"
path: /documentation/coreimage/cibicubicscaletransform/scale
url: https://developer.apple.com/documentation/coreimage/cibicubicscaletransform/scale
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# scale

*Instance Property*

The scaling factor to use on the image.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var scale: Float { get set }
```

## Discussion

Values less than 1.0 scale down the images. Values greater than 1.0 scale up the image.

## See Also

### Instance Properties

- [`aspectRatio`](aspectratio.md) — The additional horizontal scaling factor to use on the image.
- [`inputImage`](inputimage.md) — The image to use as an input image.
- [`parameterB`](parameterb.md) — The value of B to use for the cubic resampling function.
- [`parameterC`](parameterc.md) — The value of C to use for the cubic resampling function.
