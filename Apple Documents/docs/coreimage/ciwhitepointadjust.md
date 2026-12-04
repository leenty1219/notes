---
title: "CIWhitePointAdjust"
path: /documentation/coreimage/ciwhitepointadjust
url: https://developer.apple.com/documentation/coreimage/ciwhitepointadjust
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIWhitePointAdjust

*Protocol*

The properties you use to configure a white-point adjust filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIWhitePointAdjust : CIFilterProtocol
```

## Topics

### Instance Properties

- [`color`](ciwhitepointadjust/color.md) — A color to use as the white point.
- [`inputImage`](ciwhitepointadjust/inputimage.md) — The image to use as an input image.

## Relationships

### Inherits From

- [`CIFilterProtocol`](cifilterprotocol.md) — The properties you use to configure a Core Image filter.

## See Also

### Related Documentation

- [`whitePointAdjust()`](cifilter-swift.class/whitepointadjust().md) — Adjusts the image’s white-point.

### Protocols

- [`CIColorAbsoluteDifference`](cicolorabsolutedifference.md)
- [`CIColorClamp`](cicolorclamp.md) — The properties you use to configure a color clamp filter.
- [`CIColorControls`](cicolorcontrols.md) — The properties you use to configure a color controls filter.
- [`CIColorMatrix`](cicolormatrix.md) — The properties you use to configure a color matrix filter.
- [`CIColorPolynomial`](cicolorpolynomial.md) — The properties you use to configure a color polynomial filter.
- [`CIColorThreshold`](cicolorthreshold.md)
- [`CIColorThresholdOtsu`](cicolorthresholdotsu.md)
- [`CIDepthToDisparity`](cidepthtodisparity.md) — The properties you use to configure a depth-to-disparity filter.
- [`CIDisparityToDepth`](cidisparitytodepth.md) — The properties you use to configure a disparity-to-depth filter.
- [`CIExposureAdjust`](ciexposureadjust.md) — The properties you use to configure an exposure adjust filter.
- [`CIGammaAdjust`](cigammaadjust.md) — The properties you use to configure a gamma adjust filter.
- [`CIHueAdjust`](cihueadjust.md) — The properties you use to configure a hue adjust filter.
- [`CILinearToSRGBToneCurve`](cilineartosrgbtonecurve.md) — The properties you use to configure a linear-to-sRGB filter.
- [`CISRGBToneCurveToLinear`](cisrgbtonecurvetolinear.md) — The properties you use to configure an sRGB-to-linear filter.
- [`CISystemToneMap`](cisystemtonemap.md) — The protocol for the System Tone Map filter.
