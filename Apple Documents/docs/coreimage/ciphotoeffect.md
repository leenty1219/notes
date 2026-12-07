---
title: "CIPhotoEffect"
path: /documentation/coreimage/ciphotoeffect
url: https://developer.apple.com/documentation/coreimage/ciphotoeffect
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIPhotoEffect

*Protocol*

The properties you use to configure a photo-effect filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIPhotoEffect : CIFilterProtocol
```

## Topics

### Instance Properties

- [`inputImage`](ciphotoeffect/inputimage.md) — The image to use as an input image.
- [`extrapolate`](ciphotoeffect/extrapolate.md) — Extrapolate for RGB values outside of the range 0.0 to 1.0.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`photoEffectChrome()`](cifilter-swift.class/photoeffectchrome().md) — Exaggerates an image’s colors.
- [`photoEffectFade()`](cifilter-swift.class/photoeffectfade().md) — Diminishes an image’s colors.
- [`photoEffectInstant()`](cifilter-swift.class/photoeffectinstant().md) — Desaturates an image’s colors.
- [`photoEffectMono()`](cifilter-swift.class/photoeffectmono().md) — Adjust an image’s colors to black and white.
- [`photoEffectNoir()`](cifilter-swift.class/photoeffectnoir().md) — Adjusts an image’s colors to black and white and intensifies the contrast.
- [`photoEffectProcess()`](cifilter-swift.class/photoeffectprocess().md) — Lowers the contrast of the input image.
- [`photoEffectTonal()`](cifilter-swift.class/photoeffecttonal().md) — Adjusts an image’s colors to black and white.
- [`photoEffectTransfer()`](cifilter-swift.class/photoeffecttransfer().md) — Brightens an image’s colors.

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
- [`CIDocumentEnhancer`](cidocumentenhancer.md) — The properties you use to configure a document enhancer filter.
- [`CIFalseColor`](cifalsecolor.md) — The properties you use to configure a false color filter.
- [`CILabDeltaE`](cilabdeltae.md) — The properties you use to configure a Lab Delta E filter.
- [`CIMaskToAlpha`](cimasktoalpha.md) — The properties you use to configure a mask-to-alpha filter.
