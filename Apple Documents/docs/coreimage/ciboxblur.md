---
title: "CIBoxBlur"
path: /documentation/coreimage/ciboxblur
url: https://developer.apple.com/documentation/coreimage/ciboxblur
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIBoxBlur

*Protocol*

The properties you use to configure a box blur filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIBoxBlur : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciboxblur/inputimage.md) — The image to use as an input image.
- [`radius`](ciboxblur/radius.md) — The radius of the blur, in pixels.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`boxBlur()`](cifilter-swift.class/boxblur().md) — Applies a square-shaped blur to an area of an image.

### Protocols

- [`CIBokehBlur`](cibokehblur.md) — The properties you use to configure a bokeh blur filter.
- [`CIDiscBlur`](cidiscblur.md) — The properties you use to configure a disc blur filter.
- [`CIGaussianBlur`](cigaussianblur.md) — The properties you use to configure a Gaussian blur filter.
- [`CIMaskedVariableBlur`](cimaskedvariableblur.md) — The properties you use to configure a masked variable blur filter.
- [`CIMedian`](cimedian.md) — The properties you use to configure a median filter.
- [`CIMorphologyGradient`](cimorphologygradient.md) — The properties you use to configure a morphology gradient filter.
- [`CIMorphologyMaximum`](cimorphologymaximum.md) — The properties you use to configure a morphology maximum filter.
- [`CIMorphologyMinimum`](cimorphologyminimum.md) — The properties you use to configure a morphology minimum filter.
- [`CIMorphologyRectangleMaximum`](cimorphologyrectanglemaximum.md) — The properties you use to configure a morphology rectangle maximum filter.
- [`CIMorphologyRectangleMinimum`](cimorphologyrectangleminimum.md) — The properties you use to configure a morphology rectangle minimum filter.
- [`CIMotionBlur`](cimotionblur.md) — The properties you use to configure a motion blur filter.
- [`CINoiseReduction`](cinoisereduction.md) — The properties you use to configure a noise reduction filter.
- [`CIZoomBlur`](cizoomblur.md) — The properties you use to configure a zoom blur filter.
