---
title: "CIMorphologyRectangleMaximum"
path: /documentation/coreimage/cimorphologyrectanglemaximum
url: https://developer.apple.com/documentation/coreimage/cimorphologyrectanglemaximum
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIMorphologyRectangleMaximum

*Protocol*

The properties you use to configure a morphology rectangle maximum filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIMorphologyRectangleMaximum : CIFilterProtocol
```

## Topics

### Instance Properties

- [`height`](cimorphologyrectanglemaximum/height.md) — The height, in pixels, of the morphological structuring element.
- [`inputImage`](cimorphologyrectanglemaximum/inputimage.md) — The image to use as an input image.
- [`width`](cimorphologyrectanglemaximum/width.md) — The width, in pixels, of the morphological structuring element.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`morphologyRectangleMaximum()`](cifilter-swift.class/morphologyrectanglemaximum().md) — Blurs a rectangular area by enlarging contrasting pixels.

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
- [`CIMorphologyRectangleMinimum`](cimorphologyrectangleminimum.md) — The properties you use to configure a morphology rectangle minimum filter.
- [`CIMotionBlur`](cimotionblur.md) — The properties you use to configure a motion blur filter.
- [`CINoiseReduction`](cinoisereduction.md) — The properties you use to configure a noise reduction filter.
- [`CIZoomBlur`](cizoomblur.md) — The properties you use to configure a zoom blur filter.
