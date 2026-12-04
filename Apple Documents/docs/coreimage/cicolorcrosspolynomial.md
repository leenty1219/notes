---
title: "CIColorCrossPolynomial"
path: /documentation/coreimage/cicolorcrosspolynomial
url: https://developer.apple.com/documentation/coreimage/cicolorcrosspolynomial
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIColorCrossPolynomial

*Protocol*

The properties you use to configure a color cross-polynomial filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIColorCrossPolynomial : CIFilterProtocol
```

## Topics

### Instance Properties

- [`blueCoefficients`](cicolorcrosspolynomial/bluecoefficients.md) — Polynomial coefficients for the blue channel.
- [`greenCoefficients`](cicolorcrosspolynomial/greencoefficients.md) — Polynomial coefficients for the green channel.
- [`inputImage`](cicolorcrosspolynomial/inputimage.md) — The image to use as an input image.
- [`redCoefficients`](cicolorcrosspolynomial/redcoefficients.md) — Polynomial coefficients for the red channel.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`colorCrossPolynomial()`](cifilter-swift.class/colorcrosspolynomial().md) — Adjusts an image’s color by applying polynomial cross-products.

### Protocols

- [`CIColorCube`](cicolorcube.md) — The properties you use to configure a color cube filter.
- [`CIColorCubeWithColorSpace`](cicolorcubewithcolorspace.md) — The properties you use to configure a color cube with color space filter.
- [`CIColorCubesMixedWithMask`](cicolorcubesmixedwithmask.md) — The properties you use to configure a color cube mixed with mask filter.
- [`CIColorCurves`](cicolorcurves.md) — The properties you use to configure a color curves filter.
- [`CIColorInvert`](cicolorinvert.md) — The properties you use to configure a color invert filter.
- [`CIColorMap`](cicolormap.md) — The properties you use to configure a color map filter.
- [`CIColorMonochrome`](cicolormonochrome.md) — The properties you use to configure a color monochrome filter.
- [`CIConvertLab`](ciconvertlab.md)
- [`CIDither`](cidither.md) — The properties you use to configure a dither filter.
- [`CIColorPosterize`](cicolorposterize.md) — The properties you use to configure a color posterize filter.
- [`CIDocumentEnhancer`](cidocumentenhancer.md) — The properties you use to configure a document enhancer filter.
- [`CIFalseColor`](cifalsecolor.md) — The properties you use to configure a false color filter.
- [`CILabDeltaE`](cilabdeltae.md) — The properties you use to configure a Lab Delta E filter.
- [`CIMaskToAlpha`](cimasktoalpha.md) — The properties you use to configure a mask-to-alpha filter.
- [`CIMaximumComponent`](cimaximumcomponent.md) — The properties you use to configure a maximum component filter.
