---
title: "CIMorphologyRectangleMinimum"
path: /documentation/coreimage/cimorphologyrectangleminimum
url: https://developer.apple.com/documentation/coreimage/cimorphologyrectangleminimum
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIMorphologyRectangleMinimum

*Protocol*

The properties you use to configure a morphology rectangle minimum filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIMorphologyRectangleMinimum : CIFilterProtocol
```

## Topics

### Instance Properties

- [`height`](cimorphologyrectangleminimum/height.md) — The height, in pixels, of the morphological structuring element.
- [`inputImage`](cimorphologyrectangleminimum/inputimage.md) — The image to use as an input image.
- [`width`](cimorphologyrectangleminimum/width.md) — The width, in pixels, of the morphological structuring element.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`morphologyRectangleMinimum()`](cifilter-swift.class/morphologyrectangleminimum().md) — Blurs a rectangular area by reducing contrasting pixels.

### Protocols

- [`CIBokehBlur`](cibokehblur.md) — The properties you use to configure a bokeh blur filter.
- [`CIBoxBlur`](ciboxblur.md) — The properties you use to configure a box blur filter.
- [`CIDiscBlur`](cidiscblur.md) — The properties you use to configure a disc blur filter.
- [`CIGaussianBlur`](cigaussianblur.md) — The properties you use to configure a Gaussian blur filter.
- [`CIMaskedVariableBlur`](cimaskedvariableblur.md) — The properties you use to configure a masked variable blur filter.
- [`CIMedian`](cimedian.md) — The properties you use to configure a median filter.
- [`CIMorphologyGradient`](cimorphologygradient.md) — The properties you use to configure a morphology gradient filter.
- [`CIMorphologyMaximum`](cimorphologymaximum.md) — The properties you use to configure a morphology maximum filter.
- [`CIMorphologyMinimum`](cimorphologyminimum.md) — The properties you use to configure a morphology minimum filter.
- [`CIMorphologyRectangleMaximum`](cimorphologyrectanglemaximum.md) — The properties you use to configure a morphology rectangle maximum filter.
- [`CIMotionBlur`](cimotionblur.md) — The properties you use to configure a motion blur filter.
- [`CINoiseReduction`](cinoisereduction.md) — The properties you use to configure a noise reduction filter.
- [`CIZoomBlur`](cizoomblur.md) — The properties you use to configure a zoom blur filter.
