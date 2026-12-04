---
title: "CIMorphologyMaximum"
path: /documentation/coreimage/cimorphologymaximum
url: https://developer.apple.com/documentation/coreimage/cimorphologymaximum
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIMorphologyMaximum

*Protocol*

The properties you use to configure a morphology maximum filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIMorphologyMaximum : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](cimorphologymaximum/inputimage.md) — The image to use as an input image.
- [`radius`](cimorphologymaximum/radius.md) — The radius of the circular morphological structuring element.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`morphologyMaximum()`](cifilter-swift.class/morphologymaximum().md) — Blurs a circular area by enlarging contrasting pixels.

### Protocols

- [`CIBokehBlur`](cibokehblur.md) — The properties you use to configure a bokeh blur filter.
- [`CIBoxBlur`](ciboxblur.md) — The properties you use to configure a box blur filter.
- [`CIDiscBlur`](cidiscblur.md) — The properties you use to configure a disc blur filter.
- [`CIGaussianBlur`](cigaussianblur.md) — The properties you use to configure a Gaussian blur filter.
- [`CIMaskedVariableBlur`](cimaskedvariableblur.md) — The properties you use to configure a masked variable blur filter.
- [`CIMedian`](cimedian.md) — The properties you use to configure a median filter.
- [`CIMorphologyGradient`](cimorphologygradient.md) — The properties you use to configure a morphology gradient filter.
- [`CIMorphologyMinimum`](cimorphologyminimum.md) — The properties you use to configure a morphology minimum filter.
- [`CIMorphologyRectangleMaximum`](cimorphologyrectanglemaximum.md) — The properties you use to configure a morphology rectangle maximum filter.
- [`CIMorphologyRectangleMinimum`](cimorphologyrectangleminimum.md) — The properties you use to configure a morphology rectangle minimum filter.
- [`CIMotionBlur`](cimotionblur.md) — The properties you use to configure a motion blur filter.
- [`CINoiseReduction`](cinoisereduction.md) — The properties you use to configure a noise reduction filter.
- [`CIZoomBlur`](cizoomblur.md) — The properties you use to configure a zoom blur filter.
