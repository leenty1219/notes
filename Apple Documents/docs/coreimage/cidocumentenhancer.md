---
title: "CIDocumentEnhancer"
path: /documentation/coreimage/cidocumentenhancer
url: https://developer.apple.com/documentation/coreimage/cidocumentenhancer
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIDocumentEnhancer

*Protocol*

The properties you use to configure a document enhancer filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIDocumentEnhancer : CIFilterProtocol
```

## Topics

### Instance Properties

- [`amount`](cidocumentenhancer/amount.md) — The amount of enhancement.
- [`inputImage`](cidocumentenhancer/inputimage.md) — The image to use as an input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`documentEnhancer()`](cifilter-swift.class/documentenhancer().md) — Adjusts an image’s shadows and contrast.

### Protocols

- [`CIColorCrossPolynomial`](cicolorcrosspolynomial.md) — The properties you use to configure a color cross-polynomial filter.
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
- [`CIFalseColor`](cifalsecolor.md) — The properties you use to configure a false color filter.
- [`CILabDeltaE`](cilabdeltae.md) — The properties you use to configure a Lab Delta E filter.
- [`CIMaskToAlpha`](cimasktoalpha.md) — The properties you use to configure a mask-to-alpha filter.
- [`CIMaximumComponent`](cimaximumcomponent.md) — The properties you use to configure a maximum component filter.
